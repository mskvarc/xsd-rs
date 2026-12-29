//! The error of every operation on literals and values.

use crate::{
    Datatype,
    SimpleType,
    error::{
        ErrorKind,
        Limit,
        Reason,
        cause::{Cause, Requirement},
        place::Place,
    },
    facet::FacetKind,
    scan::fault::Fault,
};
use core::{error, hint::cold_path, ops::Range};

mod message;

/// Why a literal or a value is refused, by which datatype, and where.
///
/// The message is one sentence with the datatype, the reason and the place. It does not repeat the literal, which an
/// error does not own.
///
/// ```
/// use xsd_rs::{Datatype, error::ErrorKind};
///
/// let error = Datatype::Date.validate("2002-02-30").unwrap_err();
/// assert_eq!(
///     error.to_string(),
///     "not an xs:date at byte 8, because February 2002 has 28 days"
/// );
/// assert_eq!(error.kind(), ErrorKind::Lexical);
/// assert_eq!(*error.simple_type(), Datatype::Date);
/// assert_eq!(error.position(), Some(8));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    /// The class of the fault.
    kind: ErrorKind,
    /// The datatype that refused, with lists and unions looked into.
    simple_type: SimpleType,
    /// Where the fault is in the literal, and what the message says after "because".
    place: Place,
}

impl Error {
    /// The error of `kind` for a datatype, without a place.
    pub(crate) fn new(kind: ErrorKind, simple_type: impl Into<SimpleType>) -> Error {
        Error {
            kind,
            simple_type: simple_type.into(),
            place: Place::Nowhere(None),
        }
    }

    /// The error of `kind` for a datatype, with what led to it and without a place.
    #[cold]
    pub(crate) fn because(kind: ErrorKind, simple_type: impl Into<SimpleType>, cause: impl Into<Cause>) -> Error {
        Error {
            kind,
            simple_type: simple_type.into(),
            place: Place::Nowhere(Some(cause.into())),
        }
    }

    /// The error for a literal or a value that is beyond `limit`.
    #[cold]
    pub(crate) fn unsupported(simple_type: impl Into<SimpleType>, limit: Limit) -> Error {
        Error::because(ErrorKind::Unsupported, simple_type, limit)
    }

    /// The error for a value of a datatype that a type outside this crate does not hold.
    #[cold]
    pub(crate) fn no_counterpart(datatype: Datatype, requirement: Requirement) -> Error {
        Error::because(ErrorKind::NoCounterpart, datatype, requirement)
    }

    /// The error for a literal that the grammar of a datatype refuses.
    ///
    /// It is a handful of stores. As a function of its own it would go through memory, and then the reading of a valid
    /// literal needs a stack frame too.
    #[inline]
    pub(crate) fn lexical(simple_type: impl Into<SimpleType>, fault: Fault) -> Error {
        cold_path();
        Error {
            kind: ErrorKind::Lexical,
            simple_type: simple_type.into(),
            place: Place::Byte(fault),
        }
    }

    /// The error for a literal of an integer that is not in the range of the built-in `datatype`. No place in it is at
    /// fault.
    #[inline]
    pub(crate) fn out_of_range(datatype: Datatype) -> Error {
        cold_path();
        Error::new(ErrorKind::Lexical, datatype)
    }

    /// The same error for a definition over the datatype that refused, which is named in its place.
    #[cold]
    pub(crate) fn named(self, simple_type: &SimpleType) -> Error {
        // The number of a pattern or an assertion counts in the datatype that refused.
        let place = if self.simple_type == *simple_type {
            self.place
        } else {
            self.place.without_index()
        };
        Error {
            simple_type: simple_type.clone(),
            place,
            ..self
        }
    }

    /// The error of a list for the refused item that has these bytes of its literal. The place of the fault, which counts in
    /// the item so far, then counts in the list.
    #[cold]
    pub(crate) fn in_item(self, item: Range<usize>) -> Error {
        Error {
            place: self.place.in_item(item),
            ..self
        }
    }

    /// The error of `datatype` for a value with a part that `self` refuses. The place in the part is left out.
    #[cold]
    pub(crate) fn of_part_of(self, datatype: Datatype) -> Error {
        Error {
            simple_type: SimpleType::from(datatype),
            ..self.without_place()
        }
    }

    /// The same error for an item of a value, which has no literal with places.
    #[cold]
    pub(crate) fn without_place(self) -> Error {
        Error {
            place: Place::Nowhere(self.place.cause()),
            ..self
        }
    }

    /// The same error with another kind.
    pub(crate) fn with_kind(self, kind: ErrorKind) -> Error {
        Error { kind, ..self }
    }

    /// The same error with another kind where it says that a rule is broken. One that leaves the answer open stays as it is.
    pub(crate) fn violation_as(self, kind: ErrorKind) -> Error {
        if self.is_violation() { self.with_kind(kind) } else { self }
    }

    /// Whether only the context or a limit stands against a literal, so that a rule that refuses it for certain goes first.
    pub(crate) fn is_open(&self) -> bool {
        !self.is_violation() || self.kind == ErrorKind::Undeclared
    }

    /// The class of the fault.
    #[must_use]
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// Whether a rule is broken, so that the literal or the value is not valid.
    ///
    /// `false` never blames the literal. A limit or a missing fact kept the crate from deciding, or the literal is valid
    /// and the operation has no result for it, as `canonicalize` has none for `xs:QName`. The answer for a kind of error
    /// that a later version adds follows the same rule.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// /// The HTTP status for a literal in a request.
    /// fn status(datatype: Datatype, literal: &str) -> u16 {
    ///     match datatype.parse(literal) {
    ///         Ok(_) => 200,
    ///         Err(error) if error.is_violation() => 422,
    ///         Err(_) => 501,
    ///     }
    /// }
    ///
    /// assert_eq!(status(Datatype::Date, "2002-10-10"), 200);
    /// assert_eq!(status(Datatype::Date, "2002-02-30"), 422);
    /// assert_eq!(status(Datatype::Date, "9999999999-01-01"), 501);
    /// ```
    #[must_use]
    pub fn is_violation(&self) -> bool {
        match self.kind {
            ErrorKind::Lexical | ErrorKind::Facet | ErrorKind::ValueSpace | ErrorKind::Undeclared => true,
            ErrorKind::Unsupported
            | ErrorKind::NeedsContext
            | ErrorKind::NotationNotEnumerated
            | ErrorKind::NoCanonicalForm
            | ErrorKind::NoSingleValue
            | ErrorKind::NoCounterpart => false,
        }
    }

    /// The datatype that refused.
    ///
    /// Lists and unions are looked into and restrictions are not. It is the item type when an item of a list is refused,
    /// and the union when every member type refused. A restriction is named itself, also when a rule of its base type
    /// refused, so `many` is refused by a percentage and not by `xs:integer`.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let numbers = SimpleType::list_of(Datatype::Integer)?;
    /// let error = numbers.validate("1 two 3").unwrap_err();
    /// assert_eq!(*error.simple_type(), Datatype::Integer);
    /// assert_eq!(error.item_range(), Some(2..5));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// The error of a union does not say why its member types refused. Ask each of its
    /// [`member_types`](SimpleType::member_types) with the literal. In a list that is the [`item_range`](Error::item_range).
    ///
    /// ```
    /// use xsd_rs::{Datatype, Error, SimpleType};
    ///
    /// /// Why the literal is refused, with the reason of each member type of a union.
    /// fn explain(error: &Error, literal: &str) -> String {
    ///     let refused = error
    ///         .item_range()
    ///         .and_then(|item| literal.get(item))
    ///         .unwrap_or(literal);
    ///     let member_types = match error.facet() {
    ///         None => error.simple_type().member_types(),
    ///         Some(_) => &[],
    ///     };
    ///     let reasons: Vec<String> = member_types
    ///         .iter()
    ///         .filter_map(|member_type| member_type.validate(refused).err())
    ///         .map(|error| explain(&error, refused))
    ///         .collect();
    ///     if reasons.is_empty() {
    ///         error.reason().to_string()
    ///     } else {
    ///         reasons.join(", and ")
    ///     }
    /// }
    ///
    /// let unknown = Datatype::Token
    ///     .restrict()
    ///     .enumeration(["unknown"])
    ///     .build()?;
    /// let days = SimpleType::list_of(SimpleType::union_of([Datatype::Date.into(), unknown])?)?;
    /// let literal = "2002-10-10 2002-02-30";
    /// let error = days.validate(literal).unwrap_err();
    /// assert_eq!(
    ///     explain(&error, literal),
    ///     "February 2002 has 28 days, and the value is not `unknown`"
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn simple_type(&self) -> &SimpleType {
        &self.simple_type
    }

    /// The byte offset in the literal at which no continuation can make it valid. `None` when no single place is at fault, as
    /// for a number outside a bound. In a list, [`item_range`](Error::item_range) says which item is refused.
    #[must_use]
    pub fn position(&self) -> Option<usize> {
        self.place.position()
    }

    /// The place of the item of a list that is refused, as a range of bytes of the literal. `None` when the datatype is no
    /// list, and when the list itself is refused.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let names = "one two:three four";
    /// let error = Datatype::IdRefs.validate(names).unwrap_err();
    /// assert_eq!(
    ///     error.item_range().and_then(|item| names.get(item)),
    ///     Some("two:three")
    /// );
    /// assert_eq!(error.position(), Some(7));
    ///
    /// // Two spaces are a fault of the list, and not of an item.
    /// let error = Datatype::IdRefs.validate("one  two").unwrap_err();
    /// assert_eq!((error.position(), error.item_range()), (Some(4), None));
    /// ```
    #[must_use]
    pub fn item_range(&self) -> Option<Range<usize>> {
        self.place.item()
    }

    /// The reason alone, without the name of the datatype and the place, for a sentence of the caller.
    ///
    /// It names nothing that only the rest of the message says. As with the whole message, a later version can change the
    /// words.
    ///
    /// ```
    /// use xsd_rs::{Datatype, TypedValue};
    ///
    /// let seats = Datatype::Decimal.parse("1.5")?;
    /// let error = TypedValue::new(Datatype::Integer, seats).unwrap_err();
    /// assert_eq!(
    ///     format!("seats: {}", error.reason()),
    ///     "seats: the number has a fraction, and an integer has none"
    /// );
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn reason(&self) -> Reason {
        Reason::new(self.kind, self.simple_type.clone(), self.place.cause())
    }

    /// The facet that refused a literal or a value.
    ///
    /// It is there for the kind [`ErrorKind::Facet`], and for [`ErrorKind::ValueSpace`] and
    /// [`ErrorKind::NoCanonicalForm`] where a facet of a definition is the reason.
    ///
    /// Several facets can refuse one literal. The error names the first of them, those of the base types included, in the
    /// order `whiteSpace`, `pattern`, `explicitTimezone`, `length`, `minLength`, `maxLength`, `enumeration`, `maxInclusive`,
    /// `maxExclusive`, `minExclusive`, `minInclusive`, `totalDigits`, `fractionDigits` and `assertions`. The rules of the
    /// built-in datatype, of the items and of the member types come before all facets. For a value that is not a text, a pattern
    /// is checked last, because another literal of the value can match it.
    ///
    /// ```
    /// use xsd_rs::{Datatype, facet::FacetKind};
    ///
    /// let percentage = Datatype::Integer
    ///     .restrict()
    ///     .min_inclusive(0)
    ///     .max_inclusive(100)
    ///     .build()?;
    /// let error = percentage.validate("101").unwrap_err();
    /// assert_eq!(error.facet(), Some(FacetKind::MaxInclusive));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn facet(&self) -> Option<FacetKind> {
        self.place.cause().and_then(Cause::facet)
    }

    /// Which pattern or which assertion refused, where [`facet`](Error::facet) is [`FacetKind::Pattern`] or
    /// [`FacetKind::Assertions`]. `None` for every other reason.
    ///
    /// The number is a place in [`Facets::patterns`](crate::facet::Facets::patterns) or in `Facets::assertions`, counted from
    /// 0. They are those of [`simple_type`](Error::simple_type), with the ones of its base types first. Where several refuse,
    /// it is the first of them.
    ///
    /// The patterns of one derivation step are alternatives and count as one. The pattern of a built-in datatype counts too, so
    /// that of a restriction of `xs:NMTOKEN` has the number 1. Each assertion counts for itself, and one after the first
    /// 65,535 of a datatype has no number. The same is true of a pattern or an assertion of an item type that refuses the
    /// canonical representation of a list.
    ///
    /// ```
    /// # #[cfg(feature = "assertions")] {
    /// use xsd_rs::{Datatype, Error};
    ///
    /// /// What the user of a form reads.
    /// fn hint(error: &Error) -> &'static str {
    ///     match error.facet_index() {
    ///         Some(0) => "A discount is not negative.",
    ///         Some(1) => "A discount is a multiple of 5.",
    ///         _ => "A discount is a whole number.",
    ///     }
    /// }
    ///
    /// let discount = Datatype::Integer
    ///     .restrict()
    ///     .assertion("$value ge 0")
    ///     .assertion("$value mod 5 = 0")
    ///     .build()?;
    /// let error = discount.validate("12").unwrap_err();
    /// assert_eq!(hint(&error), "A discount is a multiple of 5.");
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn facet_index(&self) -> Option<usize> {
        self.place.cause().and_then(Cause::index)
    }

    /// The limit of the crate that is exceeded, when the kind is [`ErrorKind::Unsupported`].
    #[must_use]
    pub fn limit(&self) -> Option<Limit> {
        self.place.cause().and_then(Cause::limit)
    }
}

impl error::Error for Error {}

#[cfg(test)]
mod tests;
