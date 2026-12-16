//! System-related things.

use ecow::EcoString;
use typst_syntax::Span;

use crate::diag::Log;
use crate::engine::Engine;
use crate::foundations::{Dict, Module, NoneValue, Scope, Value, Version, func};
use crate::{Feature, Features};

/// A module with system-related things.
pub fn module(inputs: Dict) -> Module {
    module_with_features(inputs, &Features::default())
}

pub(super) fn module_with_features(inputs: Dict, features: &Features) -> Module {
    let typst_version = typst_utils::version();
    let version = Version::from_iter([
        typst_version.major(),
        typst_version.minor(),
        typst_version.patch(),
    ]);

    let mut scope = Scope::deduplicating();
    scope.define("version", version);
    scope.define("inputs", inputs);
    if features.is_enabled(Feature::Logging) {
        scope.define_func::<log>();
    }
    Module::new("sys", scope)
}

/// Logs values for debugging without producing content or stopping compilation.
///
/// This function is experimental. Enable it with `--features logging` or
/// by setting the environment variable `TYPST_FEATURES=logging`.
///
/// As with @panic, strings are displayed directly and other values are
/// converted with @repr. The command line prints logs to standard error.
///
/// ```typ
/// #let double(x) = {
///   sys.log("Doubling", x, trace: true)
///   2 * x
/// }
/// #double(21)
/// ```
///
/// A @reference:context[context expression] can run zero or more times.
/// Repeated messages are preserved, even when they have the same value and
/// source location. Evaluating arguments such as queries can itself require
/// additional layout iterations.
#[func(keywords = ["debug", "print"])]
pub fn log(
    engine: &mut Engine,
    span: Span,
    /// The values to display.
    #[variadic]
    values: Vec<Value>,
    /// Include a traceback like the one shown for @panic.
    #[named]
    #[default(false)]
    trace: bool,
    /// Only report messages from the last layout iteration. Set this to
    /// `{false}` to see how values change across
    /// @reference:context:compiler-iterations[layout iterations].
    /// Messages outside layout are reported in either case.
    ///
    /// ```typ
    /// #context sys.log(query(heading).len(), final: false)
    /// = Introduction
    /// ```
    #[named]
    #[default(true)]
    final_: bool,
) -> NoneValue {
    let mut message = EcoString::new();
    super::format_values(&mut message, &values);
    let trace = trace.then(|| engine.traceback(span));
    engine.sink.log(Log { span, message, trace, iteration: None }, final_);
    NoneValue
}
