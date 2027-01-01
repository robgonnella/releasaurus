//! Loading the key that signs commits and tags.

use crate::{
    cli::{Cli, Command, ForgeType},
    result::{Error, Result},
};
use releasaurus_core::forge::signing::{Signer, SshSigner};
use secrecy::{ExposeSecret, SecretString};
use std::{env, fs};

// Read directly rather than through clap, which prints the current value of
// its environment variables in `--help`.
const KEY_VAR: &str = "RELEASAURUS_SIGNING_KEY";
const PASSPHRASE_VAR: &str = "RELEASAURUS_SIGNING_KEY_PASSPHRASE";

impl Cli {
    /// Loads the signer for commits and tags, or `None` if no key is set. The
    /// key is ignored when the command or forge never writes anything.
    pub fn signer(&self) -> Result<Option<Box<dyn Signer>>> {
        if matches!(self.command, Command::Get { .. })
            || self.forge_args.forge == Some(ForgeType::Local)
        {
            return Ok(None);
        }

        let passphrase = secret_var(PASSPHRASE_VAR)?
            .filter(|passphrase| !passphrase.expose_secret().is_empty());

        let key = match (
            secret_var(KEY_VAR)?,
            self.forge_args.signing_key_file.as_ref(),
        ) {
            (Some(_), Some(_)) => {
                return Err(Error::InvalidArgs(format!(
                    "set either {KEY_VAR} or --signing-key-file \
                     ({KEY_VAR}_FILE), not both"
                )));
            }
            (Some(key), None) if key.expose_secret().trim().is_empty() => {
                return Err(Error::InvalidArgs(format!(
                    "{KEY_VAR} is set but empty. In CI, check that the secret \
                     exists and that this job can read it"
                )));
            }
            (Some(key), None) => key,
            // The path isn't printed, in case it was set to the key itself
            (None, Some(path)) => fs::read_to_string(path)
                .map_err(|e| {
                    Error::InvalidArgs(format!(
                        "failed to read the signing key file: {e}. \
                         --signing-key-file ({KEY_VAR}_FILE) must be a path, \
                         not the key itself"
                    ))
                })?
                .into(),
            (None, None) if passphrase.is_some() => {
                return Err(Error::InvalidArgs(format!(
                    "{PASSPHRASE_VAR} is set, but there is no signing key"
                )));
            }
            (None, None) => return Ok(None),
        };

        if self.forge_args.local_path.is_none() {
            return Err(Error::InvalidArgs(
                "a signing key needs --local-path: signing is only supported \
                 in hybrid mode"
                    .into(),
            ));
        }

        let signer = SshSigner::new(&key, passphrase.as_ref())?;

        Ok(Some(Box::new(signer)))
    }
}

fn secret_var(name: &str) -> Result<Option<SecretString>> {
    match env::var(name) {
        Ok(value) => Ok(Some(value.into())),
        Err(env::VarError::NotPresent) => Ok(None),
        // The original error contains the value
        Err(env::VarError::NotUnicode(_)) => {
            Err(Error::InvalidArgs(format!("{name} is not valid UTF-8")))
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use getrandom::{SysRng, rand_core::UnwrapErr};
    use releasaurus_core::forge;
    use ssh_key::{Algorithm, Cipher, Kdf, LineEnding, PrivateKey};
    use tempfile::TempDir;

    use super::*;

    const HYBRID_RELEASE_ARGS: &[&str] = &["release", "--local-path", "."];

    fn signing_key() -> PrivateKey {
        PrivateKey::random(&mut UnwrapErr(SysRng), Algorithm::Ed25519).unwrap()
    }

    fn encrypted_signing_key(passphrase: &str) -> PrivateKey {
        // One round keeps key derivation fast
        let kdf = Kdf::Bcrypt {
            salt: vec![1; 16],
            rounds: 1,
        };
        signing_key()
            .encrypt_with(Cipher::Aes256Ctr, kdf, 1, passphrase)
            .unwrap()
    }

    fn openssh(key: &PrivateKey) -> String {
        key.to_openssh(LineEnding::LF).unwrap().to_string()
    }

    /// Parses a command line with these variables. Any others that affect
    /// signing are unset.
    fn parse<T>(
        args: &[&str],
        vars: &[(&str, Option<&str>)],
        then: impl FnOnce(clap::error::Result<Cli>) -> T,
    ) -> T {
        let unset = [
            ("RELEASAURUS_SIGNING_KEY", None),
            ("RELEASAURUS_SIGNING_KEY_FILE", None),
            ("RELEASAURUS_SIGNING_KEY_PASSPHRASE", None),
            ("RELEASAURUS_LOCAL_PATH", None),
            ("RELEASAURUS_FORGE", None),
        ];
        // The last value given for a variable wins
        temp_env::with_vars([&unset, vars].concat(), || {
            then(Cli::try_parse_from([&["releasaurus"], args].concat()))
        })
    }

    fn load_with_signer(
        args: &[&str],
        key: Option<&str>,
        passphrase: Option<&str>,
    ) -> Result<Option<Box<dyn Signer>>> {
        let vars = [
            ("RELEASAURUS_SIGNING_KEY", key),
            ("RELEASAURUS_SIGNING_KEY_PASSPHRASE", passphrase),
        ];
        parse(args, &vars, |cli| cli.unwrap().signer())
    }

    fn assert_invalid_args(result: Result<Option<Box<dyn Signer>>>) {
        match result {
            Err(Error::InvalidArgs(_)) => {}
            Err(err) => panic!("expected InvalidArgs, got: {err:?}"),
            Ok(signer) => panic!(
                "expected InvalidArgs, got a signer: {}",
                signer.is_some()
            ),
        }
    }

    #[test]
    fn every_command_that_writes_loads_the_key() {
        let key = openssh(&signing_key());

        for command in ["release-pr", "release", "release-direct", "start-next"]
        {
            let args = [command, "--local-path", "."];
            let signer = load_with_signer(&args, Some(&key), None).unwrap();
            assert!(signer.is_some(), "command: {command}");
        }
    }

    #[test]
    fn loads_the_key_from_a_file() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("key");
        std::fs::write(&path, openssh(&signing_key())).unwrap();
        let path = path.to_str().unwrap();

        let args =
            [HYBRID_RELEASE_ARGS, &["--signing-key-file", path]].concat();
        assert!(load_with_signer(&args, None, None).unwrap().is_some());

        let vars = [("RELEASAURUS_SIGNING_KEY_FILE", Some(path))];
        let signer =
            parse(HYBRID_RELEASE_ARGS, &vars, |cli| cli.unwrap().signer());
        assert!(signer.unwrap().is_some());
    }

    #[test]
    fn decrypts_the_key_with_the_passphrase() {
        let key = openssh(&encrypted_signing_key("correct horse"));

        let signer = load_with_signer(
            HYBRID_RELEASE_ARGS,
            Some(&key),
            Some("correct horse"),
        )
        .unwrap();

        assert!(signer.is_some());
    }

    #[test]
    fn an_empty_passphrase_without_a_key_is_not_an_error() {
        let signer =
            load_with_signer(HYBRID_RELEASE_ARGS, None, Some("")).unwrap();

        assert!(signer.is_none());
    }

    #[test]
    fn there_is_no_signer_without_a_key() {
        assert!(
            load_with_signer(HYBRID_RELEASE_ARGS, None, None)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn the_key_is_ignored_when_nothing_is_written() {
        let get: &[&str] = &["get", "current-release"];
        let local: &[&str] = &["release", "--forge", "local"];

        for args in [get, local] {
            let signer =
                load_with_signer(args, Some("not a key"), None).unwrap();
            assert!(signer.is_none(), "args: {args:?}");
        }
    }

    #[test]
    fn rejects_an_empty_key() {
        for key in ["", " \n"] {
            assert_invalid_args(load_with_signer(
                HYBRID_RELEASE_ARGS,
                Some(key),
                None,
            ));
        }
    }

    #[test]
    fn rejects_a_passphrase_without_a_key() {
        assert_invalid_args(load_with_signer(
            HYBRID_RELEASE_ARGS,
            None,
            Some("correct horse"),
        ));
    }

    #[test]
    fn rejects_two_keys() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("key");
        let key = openssh(&signing_key());
        std::fs::write(&path, &key).unwrap();
        let path = path.to_str().unwrap();

        let args =
            [HYBRID_RELEASE_ARGS, &["--signing-key-file", path]].concat();

        assert_invalid_args(load_with_signer(&args, Some(&key), None));
    }

    #[test]
    fn rejects_a_key_file_that_cannot_be_read() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("missing");
        let path = path.to_str().unwrap();

        let args =
            [HYBRID_RELEASE_ARGS, &["--signing-key-file", path]].concat();

        assert_invalid_args(load_with_signer(&args, None, None));
    }

    #[test]
    fn a_key_given_as_the_file_path_is_never_printed() {
        let key = openssh(&signing_key());
        let vars = [("RELEASAURUS_SIGNING_KEY_FILE", Some(key.as_str()))];
        let body = key.lines().nth(1).unwrap();

        let result =
            parse(HYBRID_RELEASE_ARGS, &vars, |cli| cli.unwrap().signer());
        let error = result.err().unwrap().to_string();
        assert!(!error.contains(body));

        let help = parse(&["release", "--help"], &vars, |cli| {
            cli.unwrap_err().to_string()
        });
        assert!(help.contains("RELEASAURUS_SIGNING_KEY_FILE"));
        assert!(!help.contains(body));
    }

    #[test]
    fn rejects_a_key_without_a_local_path() {
        let key = openssh(&signing_key());

        assert_invalid_args(load_with_signer(&["release"], Some(&key), None));
    }

    #[test]
    fn rejects_an_unusable_key() {
        let result =
            load_with_signer(HYBRID_RELEASE_ARGS, Some("not a key"), None);

        assert!(matches!(
            result,
            Err(Error::Forge(forge::Error::InvalidConfig(_)))
        ));
    }
}
