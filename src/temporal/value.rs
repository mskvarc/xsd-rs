//! What the nine date and time types share. Each holds a [`Moment`](crate::temporal::timeline::Moment) in its field `moment`,
//! and its datatype has some of the properties of that.

/// Writes everything of a type that does not depend on whether it always has an offset. It takes the name of the
/// readers of the literals and the primary properties of the datatype, where `time` stands for the hour, the minute and the second.
macro_rules! date_time_value {
    ($($type:ident: $form:ident, $($property:ident)+;)*) => {
        $(
            impl $crate::xsd_type::sealed::LexicalMapping for $type {
                #[inline]
                fn check(literal: &str, _: $crate::xsd_type::sealed::Internal) -> Result<(), $crate::Error> {
                    /// Checks a literal in any form.
                    #[cold]
                    #[inline(never)]
                    fn check_any_form(literal: &str) -> Result<(), $crate::Error> {
                        match $crate::temporal::representation::$form(literal, |_, _| ()) {
                            Ok(()) => Ok(()),
                            Err(fault) => Err($crate::Error::lexical($crate::Datatype::$type, fault)),
                        }
                    }

                    match $crate::temporal::usual_form::$form(literal, |_, _, _| ()) {
                        Some(()) => Ok(()),
                        None => check_any_form(literal),
                    }
                }

                #[inline]
                fn read_common<R>(literal: &str, _: $crate::xsd_type::sealed::Internal, then: impl FnOnce(Self) -> R) -> Option<R> {
                    $crate::temporal::usual_form::$form(literal, |properties, timezone_offset, _| {
                        then($type {
                            moment: $crate::temporal::timeline::Moment::new(properties, timezone_offset),
                        })
                    })
                }

                #[cold]
                fn read(literal: &str, _: &$crate::Context<'_>, _: $crate::xsd_type::sealed::Internal) -> Result<$type, $crate::Error> {
                    match $crate::temporal::representation::$form(literal, $crate::temporal::mapping::value) {
                        Ok(Ok(moment)) => Ok($type { moment }),
                        Ok(Err(limit)) => Err($crate::Error::unsupported($crate::Datatype::$type, limit)),
                        Err(fault) => Err($crate::Error::lexical($crate::Datatype::$type, fault)),
                    }
                }

                // Every canonical representation has the usual form, but for years below 0 and beyond 9999.
                #[inline]
                fn is_canonical(literal: &str, _: $crate::xsd_type::sealed::Internal) -> bool {
                    let is_canonical = $crate::temporal::usual_form::$form(literal, |_, _, spelling| {
                        spelling == $crate::temporal::usual_form::Spelling::Canonical
                    });
                    is_canonical.unwrap_or_else(|| {
                        $crate::temporal::representation::$form(literal, |written, offset| {
                            written.is_ok_and(|written| written.is_canonical(literal, offset))
                        }) == Ok(true)
                    })
                }
            }

            impl $crate::XsdType for $type {
                const DATATYPE: $crate::Datatype = $crate::Datatype::$type;

                /// Whether all fields and the offsets are the same.
                fn identical(&self, other: &$type) -> bool {
                    self.moment.is_identical(other.moment)
                }

                /// The order of the moments at which the values start.
                ///
                /// A value without an offset counts as UTC. If two values start at the same moment, the one without an
                /// offset comes first, and then the one with the smaller offset.
                fn total_cmp(&self, other: &$type) -> core::cmp::Ordering {
                    self.moment.total_order(other.moment)
                }

                fn append_to(&self, text: &mut alloc::string::String) {
                    $crate::temporal::canonical::append(text, || (self.properties(), self.moment.timezone_offset().into()));
                }
            }

            $crate::xsd_type::read_from_str!($type);
            $crate::canonical_text::debug_as_text!($type);

            impl $type {
                $($crate::temporal::value::accessors!($type $property);)+

                /// The local date and time, as far as the datatype has them.
                #[inline]
                pub(super) fn properties(self) -> $crate::temporal::model::Properties {
                    let mut properties = $crate::temporal::model::Properties::default();
                    $(properties.$property = Some(self.moment.$property());)+
                    properties
                }
            }

            /// Whether the two values start at the same moment. A value with an offset never equals one without.
            impl PartialEq for $type {
                #[inline]
                fn eq(&self, other: &$type) -> bool {
                    self.moment.is_equal(other.moment)
                }
            }

            impl Eq for $type {}

            impl core::hash::Hash for $type {
                fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
                    self.moment.hash(state);
                }
            }

            /// Writes the canonical representation. The offset stays as it is, and UTC is written as `Z`.
            ///
            /// A width and a fill apply. A precision has no effect, because the text is always whole.
            impl core::fmt::Display for $type {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    $crate::temporal::canonical::write(f, || (self.properties(), self.moment.timezone_offset().into()))
                }
            }
        )*
    };
}

/// Writes the methods of a type that give one of its properties, with the type in their documentation. Those of the time are
/// four, with one that changes the fraction.
macro_rules! accessors {
    ($type:ident year) => {
        #[doc = concat!("The year of the `", stringify!($type), "`. Year 0 is 1 BCE, and year −1 is 2 BCE.")]
        #[inline]
        #[must_use]
        pub fn year(self) -> i64 {
            self.moment.year()
        }
    };
    ($type:ident month) => {
        #[doc = concat!("The month of the `", stringify!($type), "`, from 1 to 12.")]
        #[inline]
        #[must_use]
        pub fn month(self) -> u8 {
            self.moment.month()
        }
    };
    ($type:ident day) => {
        #[doc = concat!("The day of the month of the `", stringify!($type), "`, from 1 to 31.")]
        #[inline]
        #[must_use]
        pub fn day(self) -> u8 {
            self.moment.day()
        }
    };
    ($type:ident time) => {
        #[doc = concat!("The hour of the `", stringify!($type), "`, from 0 to 23.")]
        #[inline]
        #[must_use]
        pub fn hour(self) -> u8 {
            self.moment.time().hour
        }

        #[doc = concat!("The minute of the `", stringify!($type), "`, from 0 to 59.")]
        #[inline]
        #[must_use]
        pub fn minute(self) -> u8 {
            self.moment.time().minute
        }

        #[doc = concat!("The whole second of the `", stringify!($type), "`, from 0 to 59.")]
        #[inline]
        #[must_use]
        pub fn second(self) -> u8 {
            self.moment.time().second
        }

        #[doc = concat!("The fraction of the second of the `", stringify!($type), "` in nanoseconds, from 0 to 999,999,999.")]
        #[inline]
        #[must_use]
        pub fn nanosecond(self) -> u32 {
            self.moment.time().nanosecond
        }

        #[doc = concat!("The `", stringify!($type), "` with another fraction of the second.")]
        ///
        /// # Errors
        ///
        /// Returns [`ValueSpace`](crate::error::ErrorKind::ValueSpace) above 999,999,999.
        pub fn with_nanosecond(self, nanosecond: u32) -> Result<$type, $crate::Error> {
            match self.moment.with_nanosecond(nanosecond) {
                Some(moment) => Ok($type { moment }),
                None => Err($crate::Error::because(
                    $crate::error::ErrorKind::ValueSpace,
                    $crate::Datatype::$type,
                    $crate::error::cause::Requirement::FractionOfSecond,
                )),
            }
        }
    };
}

/// Writes what the addition of a duration needs of a type.
macro_rules! with_properties {
    ($($type:ident),*) => {
        $(
            impl $type {
                /// The value that has these properties and the offset of this value. They are those of a value of the
                /// datatype.
                pub(super) fn with_properties(self, properties: $crate::temporal::model::Properties) -> $type {
                    $type {
                        moment: $crate::temporal::timeline::Moment::new(properties, self.moment.timezone_offset()),
                    }
                }
            }
        )*
    };
}

/// Writes what a type has whose offset is optional, which are the partial order, the place that a key holds, and the methods
/// for the offset. These are the types of the primitive datatypes. The text is a canonical literal of the type without an
/// offset, which stands in the examples.
macro_rules! optional_offset {
    ($($type:ident: $local:literal),*) => {
        $(
            /// The order of the moments at which the values start. `None` if only one of the two has an offset and the
            /// other is within 14 hours of it.
            impl PartialOrd for $type {
                #[inline]
                fn partial_cmp(&self, other: &$type) -> Option<core::cmp::Ordering> {
                    self.moment.order(other.moment)
                }
            }

            impl $type {
                /// The place on the timeline, which is the same for two values exactly when they are equal.
                pub(crate) fn place(self) -> $crate::temporal::timeline::Place {
                    self.moment.place()
                }

                #[doc = concat!("The offset of the `", stringify!($type), "` from UTC. `None` if it has none.")]
                #[must_use]
                pub fn timezone_offset(self) -> Option<$crate::temporal::TimezoneOffset> {
                    self.moment.timezone_offset()
                }

                #[doc = concat!("The `", stringify!($type), "` with another offset from UTC. The clock stays, and the instant changes.")]
                ///
                /// Every other field stays the same. [`without_timezone_offset`](Self::without_timezone_offset) removes
                /// the offset, and [`DateTime::at_timezone_offset`]($crate::temporal::DateTime::at_timezone_offset)
                /// keeps the instant and moves the clock.
                ///
                /// ```
                #[doc = concat!("use xsd_rs::temporal::{", stringify!($type), ", TimezoneOffset};")]
                ///
                #[doc = concat!("let local: ", stringify!($type), " = xsd_rs::parse(\"", $local, "\")?;")]
                /// let utc = local.replace_timezone_offset(TimezoneOffset::UTC);
                #[doc = concat!("assert_eq!(utc.to_string(), \"", $local, "Z\");")]
                /// # Ok::<(), xsd_rs::Error>(())
                /// ```
                #[must_use]
                pub fn replace_timezone_offset(self, offset: $crate::temporal::TimezoneOffset) -> $type {
                    self.replace_optional_offset(Some(offset))
                }

                #[doc = concat!("The `", stringify!($type), "` without an offset from UTC. The clock stays.")]
                ///
                /// Every other field stays the same, and so does a value that has no offset.
                ///
                /// ```
                #[doc = concat!("use xsd_rs::temporal::", stringify!($type), ";")]
                ///
                #[doc = concat!("let utc: ", stringify!($type), " = xsd_rs::parse(\"", $local, "Z\")?;")]
                #[doc = concat!("assert_eq!(utc.without_timezone_offset().to_string(), \"", $local, "\");")]
                /// # Ok::<(), xsd_rs::Error>(())
                /// ```
                #[must_use]
                pub fn without_timezone_offset(self) -> $type {
                    self.replace_optional_offset(None)
                }

                /// The value with this offset in place of its own, or without one for `None`. The clock stays.
                pub(crate) fn replace_optional_offset(self, offset: Option<$crate::temporal::TimezoneOffset>) -> $type {
                    $type {
                        moment: self.moment.replace_timezone_offset(offset),
                    }
                }
            }
        )*
    };
}

pub(super) use accessors;
pub(super) use date_time_value;
pub(super) use optional_offset;
pub(super) use with_properties;
