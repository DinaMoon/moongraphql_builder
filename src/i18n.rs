//! Dynamic internationalization (i18n) and localized diagnostic engine powered by [`mooni18n`].
//!
//! This module preserves the full public API of `moongraphql_builder::i18n` while delegating
//! bundle storage, BCP-47 fallback chains, Unicode BiDi isolation suppression, and multi-tier
//! locale resolution to [`mooni18n`]'s shared global registry.
//!
//! Embedded `moongraphql_builder` FTL resources (`en-US` and `ru-RU`) are registered lazily once
//! upon first access via [`register_resource`], [`set_global_locale`], [`translate`], or [`crate::tr!`].
//!
//! ### Multi-Tier Locale Resolution Cascade
//!
//! 1. **Synchronous Thread-Local Scope (`mooni18n::with_thread_locale`).**
//! 2. **Tokio Task-Local Context (`TASK_LOCALE`):** Isolated per asynchronous task (requires `"tokio"` feature).
//! 3. **Global Process Override ([`set_global_locale`]):** Useful in tests and monolithic CLI tools.
//! 4. **Host OS Regional Settings (`sys-locale`):** Auto-detected from OS environment.
//! 5. **Canonical Default (`"en"`):** Guaranteed to contain 100% of all keys.
//!
//! ### Quick Example
//!
//! ```rust
//! use moongraphql_builder::{set_global_locale, tr};
//!
//! // English diagnostic formatting
//! set_global_locale("en");
//! let msg_en = tr!("err-gql-complexity-exceeded", "calculated" => 250, "limit" => 190);
//! println!("{}", msg_en);
//!
//! // Russian diagnostic formatting
//! set_global_locale("ru");
//! let msg_ru = tr!("err-gql-complexity-exceeded", "calculated" => 250, "limit" => 190);
//! println!("{}", msg_ru);
//! ```

use std::sync::Once;

pub use mooni18n::{FluentArgs, fluent_args, normalize_language_code};

#[cfg(feature = "tokio")]
pub use mooni18n::TASK_LOCALE;

/// Guard ensuring embedded `moongraphql_builder` FTL resources are registered exactly once.
static INIT: Once = Once::new();

/// Registers the embedded `moongraphql_builder` dictionaries (`en-US` and `ru-RU`) into
/// [`mooni18n`]'s global registry on first use.
#[inline]
fn ensure_initialized() {
    INIT.call_once(|| {
        mooni18n::register_resource("en-US", include_str!("../locales/en-US/main.ftl"));
        mooni18n::register_resource("ru-RU", include_str!("../locales/ru-RU/main.ftl"));
    });
}

/// Registers an external FTL translation resource from a dependent downstream crate.
///
/// Delegates to [`mooni18n::register_resource`] after ensuring `moongraphql_builder`'s embedded
/// dictionaries are loaded first so downstream overrides take precedence cleanly.
///
/// # Arguments
///
/// * `lang` (`&`[`str`]) — Language identifier tag (e.g. `"en-US"` or `"ru-RU"`).
/// * `source` (`&'static` [`str`]) — Static source string containing Project Fluent dictionary syntax.
///
/// # Example
///
/// ```rust
/// use moongraphql_builder::{register_resource, set_global_locale, tr};
///
/// register_resource("ru", "custom-err = Ошибка в запросе {$query}!");
/// set_global_locale("ru");
///
/// let msg = tr!("custom-err", "query" => "characters");
/// assert_eq!(msg, "Ошибка в запросе characters!");
/// ```
pub fn register_resource(lang: &str, source: &'static str) {
    ensure_initialized();
    mooni18n::register_resource(lang, source);
}

/// Sets the process-wide global default locale override.
///
/// Delegates to [`mooni18n::set_global_locale`].
///
/// # Arguments
///
/// * `locale` (`&`[`str`]) — Target language code (e.g. `"en"` or `"ru"`).
///
/// # Example
///
/// ```rust
/// use moongraphql_builder::set_global_locale;
///
/// set_global_locale("ru");
/// println!("Global locale switched to Russian");
/// ```
pub fn set_global_locale(locale: &str) {
    ensure_initialized();
    mooni18n::set_global_locale(locale);
}

/// Translates and interpolates a localized message by its dictionary key.
///
/// Ensures `moongraphql_builder`'s embedded dictionaries are registered, then delegates lookup
/// and interpolation to [`mooni18n::translate`].
///
/// # Arguments
///
/// * `key` (`&`[`str`]) — Unique message identifier.
/// * `args` ([`Option`]`<&`[`FluentArgs`]`>`) — Optional interpolation variables.
///
/// # Returns
///
/// Formatted localized [`String`]. Returns `"[key]"` if the key is missing across all bundles.
///
/// # Example
///
/// ```rust
/// use moongraphql_builder::i18n::translate;
///
/// let msg = translate("err-gql-validation", None);
/// println!("Validation message: {}", msg);
/// ```
pub fn translate(key: &str, args: Option<&FluentArgs>) -> String {
    ensure_initialized();
    mooni18n::translate(key, args)
}

/// Primary declarative macro for formatting and interpolating `moongraphql_builder` messages.
///
/// Redirects through [`translate`] so downstream crates using `moongraphql_builder::tr!` require
/// no direct dependency on `mooni18n`.
///
/// # Syntax
///
/// * `tr!("key")` — Static key lookup without parameters.
/// * `tr!("key", "param" => value)` — Message with dynamic interpolation arguments.
///
/// # Examples
///
/// ```rust
/// use moongraphql_builder::tr;
///
/// let error = tr!("err-val-range", "arg" => "limit", "query" => "animes", "range" => "1..=50", "got" => 100);
/// println!("{}", error);
/// ```
#[macro_export]
macro_rules! tr {
    ($key:expr) => {
        $crate::i18n::translate($key, ::core::option::Option::None)
    };
    ($key:expr, $($name:expr => $val:expr),+ $(,)?) => {{
        let mut args = $crate::i18n::FluentArgs::new();
        $( args.set($name, $val.to_string()); )+
        $crate::i18n::translate($key, ::core::option::Option::Some(&args))
    }};
}
