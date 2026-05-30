//! Key bindings with optional help metadata. Port of `bubbles/key/key.go`.
//!
//! `Binding` groups a set of keystroke strings (e.g. `"ctrl+c"`, `"up"`,
//! `"k"`) with optional short-help text and an enabled flag. [`matches`]
//! checks whether a [`bubbletea_rs::KeyPressMsg`] (or anything implementing
//! `Display`) corresponds to one of the bindings.

use std::fmt::Display;

/// Help text for a single keybinding.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Help {
    pub key: String,
    pub desc: String,
}

/// A set of keys, optional help text, and an enabled flag.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Binding {
    keys: Vec<String>,
    help: Help,
    disabled: bool,
}

impl Binding {
    /// Create an empty binding. Chain `.with_keys` / `.with_help` etc.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_keys<I, S>(mut self, keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.keys = keys.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_help(mut self, key: impl Into<String>, desc: impl Into<String>) -> Self {
        self.help = Help {
            key: key.into(),
            desc: desc.into(),
        };
        self
    }

    pub fn with_disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    pub fn set_keys<I, S>(&mut self, keys: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.keys = keys.into_iter().map(Into::into).collect();
    }

    pub fn keys(&self) -> &[String] {
        &self.keys
    }

    pub fn set_help(&mut self, key: impl Into<String>, desc: impl Into<String>) {
        self.help = Help {
            key: key.into(),
            desc: desc.into(),
        };
    }

    pub fn help(&self) -> &Help {
        &self.help
    }

    /// Whether this binding is currently active. Disabled bindings (and
    /// bindings without any keys) never match and don't appear in help.
    pub fn enabled(&self) -> bool {
        !self.disabled && !self.keys.is_empty()
    }

    pub fn set_enabled(&mut self, v: bool) {
        self.disabled = !v;
    }

    /// Remove keys and help text. A step beyond disabling, since applications
    /// can re-enable disabled bindings based on state.
    pub fn unbind(&mut self) {
        self.keys.clear();
        self.help = Help::default();
    }
}

/// True if `k`'s `Display` representation matches any key in any of the given
/// enabled bindings. Mirrors Go's `key.Matches(msg, bindings...)`.
pub fn matches<K: Display>(k: &K, bindings: &[&Binding]) -> bool {
    let keys = k.to_string();
    for b in bindings {
        if !b.enabled() {
            continue;
        }
        for v in &b.keys {
            if &keys == v {
                return true;
            }
        }
    }
    false
}

/// Convenience for matching against a single binding.
pub fn matches_binding<K: Display>(k: &K, b: &Binding) -> bool {
    matches(k, &[b])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binding_enabled() {
        let mut b = Binding::new()
            .with_keys(["k", "up"])
            .with_help("↑/k", "move up");
        assert!(b.enabled());

        b.set_enabled(false);
        assert!(!b.enabled());

        b.set_enabled(true);
        b.unbind();
        assert!(!b.enabled());
    }

    #[test]
    fn matches_uses_display() {
        let b = Binding::new().with_keys(["ctrl+c", "q"]);
        assert!(matches(&"q", &[&b]));
        assert!(matches(&"ctrl+c", &[&b]));
        assert!(!matches(&"x", &[&b]));
    }

    #[test]
    fn disabled_does_not_match() {
        let b = Binding::new().with_keys(["q"]).with_disabled();
        assert!(!matches(&"q", &[&b]));
    }
}
