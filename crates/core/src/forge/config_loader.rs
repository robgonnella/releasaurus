//! Loads `releasaurus.toml` from a repository via a [`Forge`].

use crate::{
    config::{Config, DEFAULT_CONFIG_FILE},
    forge::{request::GetFileContentRequest, traits::Forge},
    result::{ReleasaurusError, Result},
};

/// Forge-neutral directory searched for the config file.
const SHARED_CONFIG_DIR: &str = ".config";

/// Load and parse `releasaurus.toml` from the repository.
///
/// `base_branch` defaults to the forge's default branch.
///
/// With a `config_path`, only that file is read, and it is an error for it
/// to be missing. Otherwise the first file found in these locations is used,
/// and [`Config::default`] if there is none:
///
/// 1. the repository root
/// 2. `.config/`
/// 3. each of the forge's [`config_dirs`][Forge::config_dirs]
///
/// Runs before a [`ForgeManager`][crate::forge::manager::ForgeManager]
/// exists, because the config supplies the search depths the forge is
/// configured with.
pub async fn load_config(
    forge: &dyn Forge,
    base_branch: Option<&str>,
    config_path: Option<&str>,
) -> Result<Config> {
    let branch = base_branch
        .map(String::from)
        .unwrap_or_else(|| forge.default_branch());

    let candidates = match config_path {
        Some(path) => vec![path.to_string()],
        None => search_paths(forge),
    };

    for path in &candidates {
        let content = forge
            .get_file_content(GetFileContentRequest {
                branch: Some(branch.clone()),
                path: path.clone(),
            })
            .await?;

        if let Some(content) = content {
            log::info!(
                "loaded configuration from forge (branch: {branch}, \
                 config: {path})"
            );

            return toml::from_str(&content).map_err(|e| {
                ReleasaurusError::invalid_config(format!(
                    "failed to parse {path}: {e}"
                ))
            });
        }
    }

    if let Some(path) = config_path {
        return Err(ReleasaurusError::invalid_config(format!(
            "configuration file not found at: {path}"
        )));
    }

    log::info!(
        "no configuration found on branch {branch} (searched: {}): \
         using default",
        candidates.join(", ")
    );

    Ok(Config::default())
}

fn search_paths(forge: &dyn Forge) -> Vec<String> {
    let mut paths = vec![
        DEFAULT_CONFIG_FILE.to_string(),
        format!("{SHARED_CONFIG_DIR}/{DEFAULT_CONFIG_FILE}"),
    ];

    paths.extend(
        forge
            .config_dirs()
            .iter()
            .map(|dir| format!("{dir}/{DEFAULT_CONFIG_FILE}")),
    );

    paths
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{forge::traits::MockForge, result::ReleasaurusError};

    const ROOT: &str = "releasaurus.toml";
    const SHARED: &str = ".config/releasaurus.toml";
    const FORGE_A: &str = ".forge-a/releasaurus.toml";
    const FORGE_B: &str = ".forge-b/releasaurus.toml";
    const FORGE_DIRS: &[&str] = &[".forge-a", ".forge-b"];

    /// A forge that serves a config at each of `paths` and nothing anywhere
    /// else. Each file names its own path as the base branch, so a test can
    /// tell which one was loaded.
    fn forge_serving(paths: &'static [&'static str]) -> MockForge {
        let mut mock = MockForge::new();

        mock.expect_get_file_content().returning(move |req| {
            Ok(paths.contains(&req.path.as_str()).then(|| {
                format!("[repository]\nbase_branch = \"{}\"\n", req.path)
            }))
        });

        mock
    }

    /// Search order: the earliest location holding a config wins, whatever
    /// exists further down.
    #[tokio::test]
    async fn uses_the_first_location_that_has_a_config() {
        let cases: [&'static [&'static str]; 4] = [
            &[ROOT, SHARED, FORGE_A, FORGE_B],
            &[SHARED, FORGE_A, FORGE_B],
            &[FORGE_A, FORGE_B],
            &[FORGE_B],
        ];

        for present in cases {
            let mut mock = forge_serving(present);
            mock.expect_config_dirs().return_const(FORGE_DIRS);

            let config = load_config(&mock, Some("main"), None).await.unwrap();

            assert_eq!(
                config.repository.base_branch.as_deref(),
                Some(present[0]),
                "present: {present:?}"
            );
        }
    }

    #[tokio::test]
    async fn stops_searching_once_a_config_is_found() {
        let mut mock = MockForge::new();

        mock.expect_config_dirs().return_const(FORGE_DIRS);
        mock.expect_get_file_content()
            .withf(|req| req.path == ROOT)
            .times(1)
            .returning(|_| Ok(Some(String::new())));

        load_config(&mock, Some("main"), None).await.unwrap();
    }

    /// A custom path is read *instead of* the default locations, so a
    /// config sitting in one of those is ignored.
    #[tokio::test]
    async fn reads_a_custom_path_instead_of_the_default_locations() {
        let mock = forge_serving(&["my-config.toml", ROOT, SHARED]);

        let config = load_config(&mock, Some("main"), Some("my-config.toml"))
            .await
            .unwrap();

        assert_eq!(
            config.repository.base_branch.as_deref(),
            Some("my-config.toml")
        );
    }

    /// Asking for a specific file that isn't there is an error; falling back
    /// would silently ignore what the caller asked for.
    #[tokio::test]
    async fn errors_when_a_custom_path_is_missing() {
        let mut mock = MockForge::new();

        mock.expect_get_file_content()
            .withf(|req| req.path == "nope.toml")
            .times(1)
            .returning(|_| Ok(None));

        let err = load_config(&mock, Some("main"), Some("nope.toml"))
            .await
            .unwrap_err();

        assert!(matches!(err, ReleasaurusError::InvalidConfig(_)));
    }

    #[tokio::test]
    async fn falls_back_to_defaults_when_no_config_file_exists() {
        let mut mock = forge_serving(&["something-else.toml"]);
        mock.expect_config_dirs().return_const(FORGE_DIRS);

        let config = load_config(&mock, Some("main"), None).await.unwrap();

        assert_eq!(config.repository.base_branch, None);
        assert_eq!(config.packages.len(), Config::default().packages.len());
    }

    /// Only a missing file moves the search on. Treating a failed read as
    /// missing would release with the wrong config.
    #[tokio::test]
    async fn propagates_a_forge_error_from_any_location() {
        for failing in [ROOT, SHARED, FORGE_A] {
            let mut mock = MockForge::new();

            mock.expect_config_dirs().return_const(FORGE_DIRS);
            mock.expect_get_file_content().returning(move |req| {
                if req.path == failing {
                    Err(ReleasaurusError::forge("forbidden"))
                } else {
                    Ok(None)
                }
            });

            let err = load_config(&mock, Some("main"), None).await.unwrap_err();

            assert!(
                matches!(err, ReleasaurusError::ForgeError(_)),
                "failing: {failing}"
            );
        }
    }

    #[tokio::test]
    async fn errors_on_an_invalid_config_instead_of_searching_on() {
        let mut mock = MockForge::new();

        mock.expect_config_dirs().return_const(FORGE_DIRS);
        mock.expect_get_file_content().returning(|req| {
            Ok(Some(if req.path == ROOT {
                "not valid toml".into()
            } else {
                String::new()
            }))
        });

        let err = load_config(&mock, Some("main"), None).await.unwrap_err();

        assert!(matches!(err, ReleasaurusError::InvalidConfig(_)));
    }

    /// Without an explicit base branch every lookup targets the forge's
    /// default branch, since that is where the config is read from.
    #[tokio::test]
    async fn defaults_the_branch_to_the_forge_default_branch() {
        let mut mock = MockForge::new();

        mock.expect_default_branch().returning(|| "trunk".into());
        mock.expect_config_dirs().return_const(FORGE_DIRS);
        mock.expect_get_file_content()
            .withf(|req| req.branch.as_deref() == Some("trunk"))
            .times(4)
            .returning(|_| Ok(None));

        load_config(&mock, None, None).await.unwrap();
    }
}
