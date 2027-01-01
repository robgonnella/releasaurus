//! The [`Signer`] trait and its implementations.

use crate::result::Result;
use async_trait::async_trait;
#[cfg(any(test, feature = "test-support"))]
use mockall::automock;

mod ssh;

pub use ssh::SshSigner;

/// Signs data, returning the signature separately from the data.
#[cfg_attr(any(test, feature = "test-support"), automock)]
#[async_trait]
pub trait Signer: Send + Sync {
    /// Signs `data` and returns the signature as text, with its `BEGIN` and
    /// `END` lines.
    async fn sign(&self, data: &[u8]) -> Result<String>;
}
