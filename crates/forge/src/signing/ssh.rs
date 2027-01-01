//! Signing with an OpenSSH private key.

use super::Signer;
use crate::result::{Error, Result};
use async_trait::async_trait;
use secrecy::{ExposeSecret, SecretString};
use ssh_key::{HashAlg, LineEnding, PrivateKey};

/// Namespace Git requires in SSH signatures.
const NAMESPACE: &str = "git";

/// Signs with an OpenSSH private key, in the format Git expects.
pub struct SshSigner {
    key: PrivateKey,
}

impl SshSigner {
    /// Loads `private_key`, decrypting it with `passphrase` if it is
    /// encrypted. A key that cannot be used to sign is an
    /// [`Error::InvalidConfig`].
    pub fn new(
        private_key: &SecretString,
        passphrase: Option<&SecretString>,
    ) -> Result<Self> {
        // The parser rejects blank lines and spaces after the key
        let pem = private_key.expose_secret().trim();
        let mut key = PrivateKey::from_openssh(pem).map_err(|e| {
            Error::invalid_config(format!(
                "signing key could not be read as an OpenSSH private key: {e}"
            ))
        })?;

        if key.is_encrypted() {
            let passphrase = passphrase.ok_or_else(|| {
                Error::invalid_config(
                    "signing key is encrypted, but no passphrase was given",
                )
            })?;
            key = key.decrypt(passphrase.expose_secret()).map_err(|e| {
                Error::invalid_config(format!(
                    "signing key could not be decrypted, check the \
                     passphrase: {e}"
                ))
            })?;
        }

        // Hardware keys and keys with mismatched halves can still be read
        key.sign(NAMESPACE, HashAlg::Sha512, b"")
            .and_then(|signature| {
                key.public_key().verify(NAMESPACE, b"", &signature)
            })
            .map_err(|e| {
                Error::invalid_config(format!("signing key cannot sign: {e}"))
            })?;

        Ok(Self { key })
    }
}

#[async_trait]
impl Signer for SshSigner {
    async fn sign(&self, data: &[u8]) -> Result<String> {
        self.key
            .sign(NAMESPACE, HashAlg::Sha512, data)
            .and_then(|signature| signature.to_pem(LineEnding::LF))
            .map_err(|e| Error::other(format!("failed to sign: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use getrandom::{SysRng, rand_core::UnwrapErr};
    use ssh_key::{
        Algorithm, Cipher, EcdsaCurve, Kdf, PublicKey, SshSig,
        private::{
            EcdsaKeypair, Ed25519Keypair, KeypairData, RsaKeypair,
            SkEcdsaSha2NistP256, SkEd25519,
        },
        public,
    };

    use super::*;

    const DATA: &[u8] = b"data to sign\n";
    const PASSPHRASE: &str = "correct horse";

    fn ed25519_key() -> PrivateKey {
        PrivateKey::random(&mut UnwrapErr(SysRng), Algorithm::Ed25519).unwrap()
    }

    fn encrypt(key: &PrivateKey) -> PrivateKey {
        // One round keeps key derivation fast
        let kdf = Kdf::Bcrypt {
            salt: vec![1; 16],
            rounds: 1,
        };
        key.encrypt_with(Cipher::Aes256Ctr, kdf, 1, PASSPHRASE)
            .unwrap()
    }

    fn openssh(key: &PrivateKey) -> SecretString {
        key.to_openssh(LineEnding::LF).unwrap().as_str().into()
    }

    fn assert_signed_by(key: &PublicKey, signature: &str) {
        assert!(!signature.contains('\r'));
        let signature: SshSig = signature.parse().unwrap();
        assert_eq!(signature.hash_alg(), HashAlg::Sha512);
        key.verify("git", DATA, &signature).unwrap();
    }

    fn assert_rejected(result: Result<SshSigner>) {
        match result {
            Err(Error::InvalidConfig(_)) => {}
            Err(err) => panic!("expected InvalidConfig, got: {err:?}"),
            Ok(_) => panic!("expected InvalidConfig, got a signer"),
        }
    }

    #[tokio::test]
    async fn signs_with_every_supported_key_type() {
        let rng = &mut UnwrapErr(SysRng);
        let ecdsa = [
            EcdsaCurve::NistP256,
            EcdsaCurve::NistP384,
            EcdsaCurve::NistP521,
        ]
        .map(|curve| EcdsaKeypair::random(rng, curve).unwrap());
        let mut keys: Vec<KeypairData> =
            ecdsa.into_iter().map(Into::into).collect();
        keys.push(Ed25519Keypair::random(rng).into());
        keys.push(RsaKeypair::random(rng, 2048).unwrap().into());

        for key in keys {
            let key = PrivateKey::try_from(key).unwrap();
            let signer = SshSigner::new(&openssh(&key), None).unwrap();

            let signature = signer.sign(DATA).await.unwrap();

            assert_signed_by(key.public_key(), &signature);
        }
    }

    #[tokio::test]
    async fn signs_with_an_encrypted_key() {
        let key = ed25519_key();
        let signer =
            SshSigner::new(&openssh(&encrypt(&key)), Some(&PASSPHRASE.into()))
                .unwrap();

        let signature = signer.sign(DATA).await.unwrap();

        assert_signed_by(key.public_key(), &signature);
    }

    #[tokio::test]
    async fn ignores_a_passphrase_the_key_does_not_need() {
        let key = ed25519_key();
        let signer =
            SshSigner::new(&openssh(&key), Some(&PASSPHRASE.into())).unwrap();

        let signature = signer.sign(DATA).await.unwrap();

        assert_signed_by(key.public_key(), &signature);
    }

    #[test]
    fn accepts_whitespace_around_the_key() {
        let pem = ed25519_key().to_openssh(LineEnding::LF).unwrap();
        let padded = format!("\n  {}\n\n  ", pem.as_str());

        assert!(SshSigner::new(&padded.into(), None).is_ok());
    }

    #[test]
    fn rejects_anything_but_an_openssh_private_key() {
        let key = ed25519_key();
        let public_key = key.public_key().to_openssh().unwrap();
        let other_format = key
            .to_openssh(LineEnding::LF)
            .unwrap()
            .replace("OPENSSH PRIVATE KEY", "PRIVATE KEY");

        for text in ["", "not a key", &public_key, &other_format] {
            assert_rejected(SshSigner::new(&text.into(), None));
        }
    }

    #[test]
    fn rejects_an_encrypted_key_without_a_passphrase() {
        let key = encrypt(&ed25519_key());

        assert_rejected(SshSigner::new(&openssh(&key), None));
    }

    #[test]
    fn rejects_a_wrong_passphrase() {
        let key = encrypt(&ed25519_key());

        for passphrase in ["wrong", ""] {
            assert_rejected(SshSigner::new(
                &openssh(&key),
                Some(&passphrase.into()),
            ));
        }
    }

    #[test]
    fn rejects_a_private_key_that_does_not_match_its_public_key() {
        let rng = &mut UnwrapErr(SysRng);
        let [first, second] = [(); 2]
            .map(|_| EcdsaKeypair::random(rng, EcdsaCurve::NistP256).unwrap());
        let (
            EcdsaKeypair::NistP256 { public, .. },
            EcdsaKeypair::NistP256 { private, .. },
        ) = (first, second)
        else {
            panic!("expected P-256 keys");
        };
        let key = EcdsaKeypair::NistP256 { public, private };
        let key = PrivateKey::try_from(KeypairData::from(key)).unwrap();

        assert_rejected(SshSigner::new(&openssh(&key), None));
    }

    #[test]
    fn rejects_hardware_keys() {
        let rng = &mut UnwrapErr(SysRng);
        let ed25519 = Ed25519Keypair::random(rng).public;
        let ed25519 = public::SkEd25519::new(ed25519, "ssh:");
        let ed25519 = SkEd25519::new(ed25519, 1, [1; 16]).unwrap();

        let ecdsa = EcdsaKeypair::random(rng, EcdsaCurve::NistP256).unwrap();
        let public::EcdsaPublicKey::NistP256(ecdsa) = (&ecdsa).into() else {
            panic!("expected a P-256 key");
        };
        let ecdsa = public::SkEcdsaSha2NistP256::new(ecdsa, "ssh:");
        let ecdsa = SkEcdsaSha2NistP256::new(ecdsa, 1, [1; 16]).unwrap();

        for key in [
            KeypairData::SkEd25519(ed25519),
            KeypairData::SkEcdsaSha2NistP256(ecdsa),
        ] {
            let key = PrivateKey::try_from(key).unwrap();

            assert_rejected(SshSigner::new(&openssh(&key), None));
        }
    }
}
