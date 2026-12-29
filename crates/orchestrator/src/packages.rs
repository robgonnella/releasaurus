pub mod analyzed;
pub mod prepared;
pub mod releasable;
pub mod releasable_builder;
pub mod release_pr;

use crate::packages::releasable::ReleasablePackage;
use std::collections::BTreeMap;

pub type BranchName = String;

/// Releasable packages keyed by the release branch they share. Ordered
/// so a run's commits, PRs, and changelog sections come out the same way
/// every time — the packages feeding it arrive in `HashMap` order.
pub type ReleasablePackageGroups = BTreeMap<BranchName, Vec<ReleasablePackage>>;
