//! What stays the same while one call of the crate lasts, and what holds for one step of it.

#[cfg(feature = "assertions")]
use crate::xpath::clock::Clock;
use crate::{Context, assess::entity::EntityCheck};
#[cfg(feature = "assertions")]
use core::cell::OnceCell;

/// The context of one call and its current time. The Recommendation calls this an assessment episode (XSD 1.1 Part 1 section
/// 3.13.4.2).
///
/// One call can ask the same assertion for each item of a list and for each member type of a union, and all of them see one
/// current time. So a public method makes a `Call`, and every step below it gets that one in place of the context.
#[derive(Debug)]
pub(crate) struct Call<'a> {
    /// What the caller knows.
    pub(crate) context: &'a Context<'a>,
    /// The implicit time zone and the current time, once an assertion has asked for them.
    #[cfg(feature = "assertions")]
    clock: OnceCell<Clock>,
}

/// What a step of a call knows beside the datatype and the literal or the value.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Environment<'a> {
    /// The call.
    pub(super) call: &'a Call<'a>,
    /// Which names of entities are accepted.
    pub(super) entities: EntityCheck,
}

impl<'a> Call<'a> {
    /// A call that is made with this context.
    #[inline]
    pub(crate) fn new(context: &'a Context<'a>) -> Call<'a> {
        Call {
            context,
            #[cfg(feature = "assertions")]
            clock: OnceCell::new(),
        }
    }

    /// The environment of a step that accepts these names of entities.
    #[inline]
    pub(crate) fn accepting(&'a self, entities: EntityCheck) -> Environment<'a> {
        Environment { call: self, entities }
    }

    /// The implicit time zone and the current time, which all assertions of the call share.
    #[cfg(feature = "assertions")]
    pub(crate) fn clock(&self) -> &Clock {
        self.clock.get_or_init(|| Clock::new(self.context))
    }
}

impl<'a> Environment<'a> {
    /// What the caller knows.
    #[inline]
    pub(super) fn context(self) -> &'a Context<'a> {
        self.call.context
    }

    /// The environment for the member types of a union.
    pub(super) fn in_union(self) -> Environment<'a> {
        self.call.accepting(self.entities.in_union())
    }
}
