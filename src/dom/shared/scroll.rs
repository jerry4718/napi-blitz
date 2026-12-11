//! Scroll payloads and the scroll enums shared by `Element.scroll*` and
//! `Window.scroll*`.

use blitz::dom::{
    ScrollBehavior as BlitzScrollBehavior, ScrollLogicalPosition as BlitzScrollLogicalPosition,
};
use napi::{Error, Result, Status, bindgen_prelude::Either};
use napi_derive::napi;

/// How a programmatic scroll moves.
#[napi(string_enum = "lowercase")]
pub enum ScrollBehavior {
    /// Follow the `scroll-behavior` style of the scrolled element.
    Auto,
    /// Jump to the target offset.
    Instant,
    /// Animate towards the target offset.
    Smooth,
}

impl From<ScrollBehavior> for BlitzScrollBehavior {
    fn from(value: ScrollBehavior) -> Self {
        match value {
            ScrollBehavior::Auto => BlitzScrollBehavior::Auto,
            ScrollBehavior::Instant => BlitzScrollBehavior::Instant,
            ScrollBehavior::Smooth => BlitzScrollBehavior::Smooth,
        }
    }
}

/// Where the scrolled-to element is aligned in its scroll container.
#[napi(string_enum = "lowercase")]
pub enum ScrollLogicalPosition {
    Start,
    Center,
    End,
    Nearest,
}

impl From<ScrollLogicalPosition> for BlitzScrollLogicalPosition {
    fn from(value: ScrollLogicalPosition) -> Self {
        match value {
            ScrollLogicalPosition::Start => BlitzScrollLogicalPosition::Start,
            ScrollLogicalPosition::Center => BlitzScrollLogicalPosition::Center,
            ScrollLogicalPosition::End => BlitzScrollLogicalPosition::End,
            ScrollLogicalPosition::Nearest => BlitzScrollLogicalPosition::Nearest,
        }
    }
}

/// `ScrollToOptions`. Axes left `undefined` keep their current offset for
/// `scroll`/`scrollTo` and contribute a zero delta for `scrollBy`.
#[napi(object)]
pub struct ScrollToOptions {
    pub left: Option<f64>,
    pub top: Option<f64>,
    pub behavior: Option<ScrollBehavior>,
}

/// `ScrollIntoViewOptions`. `block` defaults to `start`, `inline` to
/// `nearest`.
#[napi(object)]
pub struct ScrollIntoViewOptions {
    pub behavior: Option<ScrollBehavior>,
    pub block: Option<ScrollLogicalPosition>,
    pub inline: Option<ScrollLogicalPosition>,
}

/// Resolve the `scroll(target, target)` / `scroll(options)` overloads into a
/// pair of coordinates plus a behavior.
///
/// `base_left`/`base_top` are what an omitted axis resolves to: the current
/// offset for `scroll`/`scrollTo`, zero for `scrollBy` (which takes deltas).
pub(crate) fn resolve_scroll_args(
    first: Option<Either<ScrollToOptions, f64>>,
    second: Option<f64>,
    base_left: f64,
    base_top: f64,
) -> Result<(f64, f64, BlitzScrollBehavior)> {
    match first {
        None => Ok((base_left, base_top, BlitzScrollBehavior::Auto)),
        Some(Either::A(options)) => Ok((
            options.left.unwrap_or(base_left),
            options.top.unwrap_or(base_top),
            options.behavior.unwrap_or(ScrollBehavior::Auto).into(),
        )),
        Some(Either::B(left)) => {
            let top = second.ok_or_else(|| {
                Error::new(
                    Status::InvalidArg,
                    "second argument is required when the first argument is a number",
                )
            })?;
            Ok((left, top, BlitzScrollBehavior::Auto))
        }
    }
}
