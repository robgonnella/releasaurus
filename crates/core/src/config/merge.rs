//! Layering of partially specified config.

/// Combines two layers of the same config type.
pub trait Merge {
    /// Values set in `self` win; `fallback` fills in what `self` left unset.
    fn merge(self, fallback: Self) -> Self;
}
