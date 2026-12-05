//! The question asked before a change to many tracks at once: queuing or liking more
//! than [`BIG_CHANGE`] tracks, and emptying the Favourites playlist. The words are
//! the `Confirmation` global's (`ui/confirmation.slint`), so they stay in `@tr()`;
//! this module holds what to do on yes until the dialog is answered.

use std::cell::RefCell;

use slint::ComponentHandle;

use crate::{AppWindow, Confirmation};

/// More tracks than this at once ask first.
pub const BIG_CHANGE: usize = 500;

thread_local! {
    /// What a yes to the question Rust asked does. A question a page asked leaves
    /// it empty.
    static PENDING: RefCell<Option<Box<dyn FnOnce()>>> = RefCell::default();
}

/// Asks with `question` (one of the global's `ask-*` functions) and runs `then`
/// only on yes. The dialog opens before this returns, so the menu that led here
/// sees `Confirmation.open` straight after its action.
pub fn ask(
    window: &AppWindow,
    question: impl FnOnce(&Confirmation),
    then: impl FnOnce() + 'static,
) {
    let confirmation = window.global::<Confirmation>();
    confirmation.on_answered(|accepted| {
        let then = PENDING.with(|pending| pending.borrow_mut().take());
        if accepted && let Some(then) = then {
            then();
        }
    });
    PENDING.with(|pending| *pending.borrow_mut() = Some(Box::new(then)));
    question(&confirmation);
}
