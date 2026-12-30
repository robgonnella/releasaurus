//! Tests for next release workflow.
//!
//! Tests for:
//! - start_next_release method
//! - Creating commits for tagged packages
//! - Filtering by target packages
//! - Skipping untagged packages
//! - Committing manifest changes only

use super::common::*;
use releasaurus_config::{
    package::PackageConfigBuilder, release_type::ReleaseType,
};
use releasaurus_forge::{request::Commit, traits::MockForge};
use releasaurus_types::{Tag, TagVersion};
use semver::Version;

#[tokio::test]
async fn start_next_release_commits_only_manifest_changes() {
    // Set up mock forge expectations FIRST
    let mut mock_forge = MockForge::new();

    mock_forge
        .expect_get_latest_tags_for_prefix()
        .returning(|_, _, _, _| {
            Ok(vec![Tag {
                version: TagVersion::Semantic(Version::parse("1.0.0").unwrap()),
                ..Default::default()
            }])
        });

    mock_forge.expect_get_commits().returning(|_, _| Ok(vec![]));

    mock_forge.expect_get_file_content().returning(|req| {
        Ok(match req.path.as_str() {
            "package.json" => {
                Some(r#"{"name":"test-pkg","version":"1.0.0"}"#.into())
            }
            "CHANGELOG.md" => Some("# v1.0.0".into()),
            _ => None,
        })
    });

    mock_forge.expect_create_commit().times(1).returning(|req| {
        assert_eq!(
            req.message,
            "chore(main): bump patch version test-pkg 1.0.1"
        );

        let paths: Vec<_> = req
            .file_changes
            .iter()
            .map(|change| change.repo_path.as_str())
            .collect();
        assert_eq!(paths, ["package.json"]);
        assert!(req.file_changes[0].full_content.contains("1.0.1"));

        Ok(Commit {
            sha: "new-sha".to_string(),
        })
    });

    let orchestrator = create_test_orchestrator_with_config(
        mock_forge,
        vec![
            PackageConfigBuilder::default()
                .name(TEST_PKG_NAME)
                .path(".")
                .release_type(ReleaseType::Node)
                .build()
                .unwrap(),
        ],
        None,
    );

    orchestrator.start_next_release(None).await.unwrap();
}

#[tokio::test]
async fn start_next_release_commits_nothing_for_a_package_without_manifests() {
    let mut mock_forge = MockForge::new();

    mock_forge
        .expect_get_latest_tags_for_prefix()
        .returning(|_, _, _, _| {
            Ok(vec![Tag {
                version: TagVersion::Semantic(Version::parse("1.0.0").unwrap()),
                ..Default::default()
            }])
        });

    mock_forge.expect_get_file_content().returning(|_| Ok(None));
    mock_forge.expect_create_commit().times(0);

    let orchestrator = create_test_orchestrator(mock_forge);

    orchestrator.start_next_release(None).await.unwrap();
}

#[tokio::test]
async fn start_next_release_filters_by_target_packages() {
    // Set up mock forge expectations FIRST
    let mut mock_forge = MockForge::new();

    mock_forge
        .expect_get_latest_tags_for_prefix()
        .times(2)
        .returning(|prefix, _branch, _, _sha| {
            if prefix.contains("pkg-a") {
                Ok(vec![Tag {
                    version: TagVersion::Semantic(
                        Version::parse("1.0.0").unwrap(),
                    ),
                    ..Default::default()
                }])
            } else {
                Ok(vec![Tag {
                    version: TagVersion::Semantic(
                        Version::parse("2.0.0").unwrap(),
                    ),
                    ..Default::default()
                }])
            }
        });

    mock_forge.expect_get_commits().returning(|_, _| Ok(vec![]));

    mock_forge.expect_get_file_content().returning(|req| {
        Ok(match req.path.as_str() {
            "packages/pkg-a/package.json" => {
                Some(r#"{"name":"pkg-a","version":"1.0.0"}"#.into())
            }
            "packages/pkg-b/package.json" => {
                Some(r#"{"name":"pkg-b","version":"2.0.0"}"#.into())
            }
            _ => None,
        })
    });

    // Should only create commit for pkg-a (the targeted package)
    mock_forge.expect_create_commit().times(1).returning(|req| {
        let paths: Vec<_> = req
            .file_changes
            .iter()
            .map(|change| change.repo_path.as_str())
            .collect();
        assert_eq!(paths, ["packages/pkg-a/package.json"]);

        Ok(Commit {
            sha: "new-sha".to_string(),
        })
    });

    // Create orchestrator with two packages
    let orchestrator = create_test_orchestrator_with_config(
        mock_forge,
        vec![
            PackageConfigBuilder::default()
                .name("pkg-a")
                .path("packages/pkg-a")
                .release_type(ReleaseType::Node)
                .build()
                .unwrap(),
            PackageConfigBuilder::default()
                .name("pkg-b")
                .path("packages/pkg-b")
                .release_type(ReleaseType::Node)
                .build()
                .unwrap(),
        ],
        None,
    );

    // Only target pkg-a
    orchestrator
        .start_next_release(Some(vec!["pkg-a".to_string()]))
        .await
        .unwrap();
}

#[tokio::test]
async fn start_next_release_skips_untagged_packages() {
    // Set up mock forge expectations FIRST
    let mut mock_forge = MockForge::new();

    // Return None indicating no tag exists for this package
    mock_forge
        .expect_get_latest_tags_for_prefix()
        .returning(|_, _, _, _| Ok(vec![]));

    // Should NOT call create_commit since package has no tag
    mock_forge.expect_create_commit().times(0);

    let orchestrator = create_test_orchestrator(mock_forge);

    // Should complete without error, just skip the untagged package
    orchestrator.start_next_release(None).await.unwrap();
}
