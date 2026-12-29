//! The types of the nine date and time datatypes, with the properties of their values as numbers.

use crate::seven_properties::{SECOND, SevenProperties};
use std::hash::Hash;
use xsd_rs::{
    XsdType,
    temporal::{Date, DateTime, DateTimeStamp, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, TimezoneOffset},
};

/// A type whose datatype uses the seven-property model.
pub(crate) trait DateTimeType: Copy + Hash + PartialOrd + XsdType {
    /// The properties of the value, as the methods of the type give them.
    fn properties(self) -> SevenProperties;
}

/// Writes the trait for each type from its primary properties, where `time` stands for the hour, the minute and the second.
macro_rules! date_time_types {
    ($($type:ident: $($property:ident)+;)*) => {
        $(
            impl DateTimeType for $type {
                fn properties(self) -> SevenProperties {
                    let offset = Option::<TimezoneOffset>::from(self.timezone_offset());
                    let mut properties = SevenProperties {
                        timezone_offset: offset.map(|offset| offset.minutes().into()),
                        ..SevenProperties::default()
                    };
                    $(date_time_types!(properties, self, $property);)+
                    properties
                }
            }
        )*
    };
    ($properties:ident, $value:ident, time) => {
        $properties.hour = Some($value.hour().into());
        $properties.minute = Some($value.minute().into());
        $properties.second = Some(i128::from($value.second()) * SECOND + i128::from($value.nanosecond()));
    };
    ($properties:ident, $value:ident, $property:ident) => {
        $properties.$property = Some($value.$property().into());
    };
}

date_time_types! {
    DateTime: year month day time;
    DateTimeStamp: year month day time;
    Date: year month day;
    Time: time;
    GYearMonth: year month;
    GYear: year;
    GMonthDay: month day;
    GDay: day;
    GMonth: month;
}
