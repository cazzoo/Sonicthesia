//! Stable widget identity.

use std::hash::{DefaultHasher, Hash, Hasher};

/// Identifies a widget across frames. Equal keys give equal ids in every run.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WidgetId(pub u64);

impl WidgetId {
    pub fn new(key: &str) -> Self {
        // `DefaultHasher::new()` uses fixed keys, so the value is stable.
        let mut h = DefaultHasher::new();
        key.hash(&mut h);
        WidgetId(h.finish())
    }

    /// A child id, e.g. one item of a list: `id.with(index)`.
    pub fn with(self, child: impl Hash) -> Self {
        let mut h = DefaultHasher::new();
        self.0.hash(&mut h);
        child.hash(&mut h);
        WidgetId(h.finish())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_stable_and_distinct() {
        assert_eq!(WidgetId::new("a"), WidgetId::new("a"));
        assert_ne!(WidgetId::new("a"), WidgetId::new("b"));
        let a = WidgetId::new("a");
        assert_eq!(a.with(1), a.with(1));
        assert_ne!(a.with(1), a.with(2));
        assert_ne!(a.with(1), a);
    }
}
