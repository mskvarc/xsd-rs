//! The `explicitTimezone` facet.

use crate::{
    Value,
    definition::constraint::{Constraint, Violation},
    facet::FacetKind,
};

/// Whether the values of a date or time datatype have a time zone offset (XSD 1.1 Part 2 section 4.3.14).
///
/// ```
/// use xsd_rs::{Datatype, facet::ExplicitTimezone};
///
/// let local = Datatype::DateTime
///     .restrict()
///     .explicit_timezone(ExplicitTimezone::Prohibited)
///     .build()?;
/// assert!(local.validate("2002-10-10T12:00:00").is_ok());
/// assert!(local.validate("2002-10-10T12:00:00Z").is_err());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExplicitTimezone {
    /// Every value has an offset, as those of `xs:dateTimeStamp` do.
    Required,
    /// No value has an offset.
    Prohibited,
    /// A value may have an offset. This is the facet of the eight primitive date and time datatypes.
    Optional,
}

impl ExplicitTimezone {
    /// The value as a schema document writes it, such as `required`.
    ///
    /// ```
    /// use xsd_rs::facet::ExplicitTimezone;
    ///
    /// assert_eq!(ExplicitTimezone::Prohibited.name(), "prohibited");
    /// ```
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            ExplicitTimezone::Required => "required",
            ExplicitTimezone::Prohibited => "prohibited",
            ExplicitTimezone::Optional => "optional",
        }
    }

    /// The value that a schema document writes so. `None` for every other text. Names are case-sensitive.
    ///
    /// ```
    /// use xsd_rs::facet::ExplicitTimezone;
    ///
    /// let required = ExplicitTimezone::from_name("required");
    /// assert_eq!(required, Some(ExplicitTimezone::Required));
    /// assert_eq!(ExplicitTimezone::from_name("Required"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<ExplicitTimezone> {
        [ExplicitTimezone::Required, ExplicitTimezone::Prohibited, ExplicitTimezone::Optional]
            .into_iter()
            .find(|value| value.name() == name)
    }
}

/// Whether a date or time value has an offset. `None` for a value of another datatype.
fn has_offset(value: &Value) -> Option<bool> {
    match value {
        Value::DateTime(value) => Some(value.timezone_offset().is_some()),
        Value::Time(value) => Some(value.timezone_offset().is_some()),
        Value::Date(value) => Some(value.timezone_offset().is_some()),
        Value::GYearMonth(value) => Some(value.timezone_offset().is_some()),
        Value::GYear(value) => Some(value.timezone_offset().is_some()),
        Value::GMonthDay(value) => Some(value.timezone_offset().is_some()),
        Value::GDay(value) => Some(value.timezone_offset().is_some()),
        Value::GMonth(value) => Some(value.timezone_offset().is_some()),
        Value::String(_)
        | Value::Boolean(_)
        | Value::Decimal(_)
        | Value::Float(_)
        | Value::Double(_)
        | Value::Duration(_)
        | Value::HexBinary(_)
        | Value::Base64Binary(_)
        | Value::AnyUri(_)
        | Value::QName(_)
        | Value::Notation(_)
        | Value::List(_) => None,
    }
}

/// Whether a literal of a date or time datatype ends with an offset, as in `Z` or `+01:00`.
///
/// No other part of such a literal has a sign six bytes before the end and a colon three bytes before it.
fn ends_with_offset(literal: &str) -> bool {
    let from_end = |count| literal.bytes().nth_back(count);
    from_end(0) == Some(b'Z') || (matches!(from_end(5), Some(b'+' | b'-')) && from_end(2) == Some(b':'))
}

impl ExplicitTimezone {
    /// Checks a value against the facet (section 4.3.14.3).
    pub(super) fn check(self, value: &Value) -> Result<(), FacetKind> {
        self.allows(has_offset(value))
    }

    /// Checks a literal of a date or time datatype against the facet, whatever its value is.
    pub(super) fn check_literal(self, literal: &str) -> Result<(), FacetKind> {
        self.allows(Some(ends_with_offset(literal)))
    }

    /// Checks whether the facet allows a value with an offset or one without. `None` stands for a value that is not a date or a time.
    fn allows(self, has_offset: Option<bool>) -> Result<(), FacetKind> {
        let is_valid = match (self, has_offset) {
            (ExplicitTimezone::Optional, _) | (ExplicitTimezone::Required | ExplicitTimezone::Prohibited, None) => true,
            (ExplicitTimezone::Required, Some(has_offset)) => has_offset,
            (ExplicitTimezone::Prohibited, Some(has_offset)) => !has_offset,
        };
        if is_valid { Ok(()) } else { Err(FacetKind::ExplicitTimezone) }
    }

    /// Checks the facet of a restriction against that of its base type (section 4.3.14.4).
    pub(super) fn check_step(self, base: ExplicitTimezone) -> Result<(), Violation> {
        if base == ExplicitTimezone::Optional || base == self {
            Ok(())
        } else {
            Err(Violation {
                facet: FacetKind::ExplicitTimezone,
                constraint: Constraint::ExplicitTimezoneRestriction,
            })
        }
    }
}
