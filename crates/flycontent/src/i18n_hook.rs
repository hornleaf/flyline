//! Translation hook.
//!
//! `flycontent` is a standalone crate and cannot depend on the `flyline`
//! binary crate, where the actual localization tables live. Instead, `flyline`
//! registers its translator here during initialization. Without a registered
//! translator the hook is an identity function, so `flycontent` (and its own
//! unit tests) behave as if the locale were English.

use std::sync::OnceLock;

/// Signature of the translator registered by the host binary.
type Translator = fn(&str) -> String;

static TRANSLATOR: OnceLock<Translator> = OnceLock::new();

/// Registers the process-wide help-text translator.
///
/// Only the first call takes effect; later calls are ignored so a re-load of
/// the builtin cannot swap the table out from under a running UI.
pub fn set_translator(translator: Translator) {
    let _ = TRANSLATOR.set(translator);
}

/// Translates `text` using the registered translator, or returns it unchanged
/// when no translator has been registered.
#[must_use]
pub fn translate_help_text(text: &str) -> String {
    match TRANSLATOR.get() {
        Some(translator) => translator(text),
        None => text.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_without_translator() {
        // No translator is registered in this test binary.
        assert_eq!(translate_help_text("Suggestions"), "Suggestions");
    }
}
