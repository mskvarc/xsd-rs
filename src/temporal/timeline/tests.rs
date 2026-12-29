use crate::temporal::{
    TimezoneOffset,
    model::{Properties, TimeOfDay},
    timeline::Moment,
};
use alloc::vec::Vec;

/// The seconds of the place of a value without an offset.
fn seconds(year: Option<i64>, month: Option<u8>, day: Option<u8>, time: Option<TimeOfDay>) -> i64 {
    let offset: Option<TimezoneOffset> = None;
    Moment::new(Properties { year, month, day, time }, offset).time_on_timeline().0
}

/// The seconds of the place of a date and time without an offset, from the start of the year 1 on.
fn time_on_timeline(year: i64, month: u8, day: u8, time: Option<TimeOfDay>) -> i64 {
    seconds(Some(year), Some(month), Some(day), time) - seconds(Some(1), Some(1), Some(1), None)
}

#[test]
fn tm_23_the_place_is_the_time_on_the_timeline_of_the_recommendation() {
    let end = Some(TimeOfDay {
        hour: 23,
        minute: 59,
        second: 59,
        nanosecond: 0,
    });
    // Each number is worked out from the formula of section E.3.4 for the first day, for 1 March and for the last second.
    let years = [
        (1, 0, 5_097_600, 31_535_999),
        (0, -31_622_400, -26_438_400, -1),
        (-1, -63_158_400, -58_060_800, -31_622_401),
        (-4, -157_852_800, -152_668_800, -126_230_401),
        (-400, -12_654_403_200, -12_649_219_200, -12_622_780_801),
        (1582, 49_891_507_200, 49_896_604_800, 49_923_043_199),
        (1972, 62_198_668_800, 62_203_852_800, 62_230_291_199),
        (2_147_483_647, 67_768_038_337_593_600, 67_768_038_342_691_200, 67_768_038_369_129_599),
        (-2_147_483_648, -67_768_038_432_374_400, -67_768_038_427_190_400, -67_768_038_400_752_001),
    ];
    for (year, first, march, last) in years {
        assert_eq!(time_on_timeline(year, 1, 1, None), first, "{year}");
        assert_eq!(time_on_timeline(year, 3, 1, None), march, "{year}");
        assert_eq!(time_on_timeline(year, 12, 31, end), last, "{year}");
    }
}

#[test]
fn tm_24_absent_properties_count_as_those_of_the_last_day_of_1972() {
    let place = |year, month, day| seconds(year, month, day, None);
    let filled = |year, month, day| place(Some(year), Some(month), Some(day));
    assert_eq!(place(None, None, None), filled(1972, 12, 31));
    assert_eq!(place(None, None, Some(15)), filled(1972, 12, 15));
    assert_eq!(place(None, Some(2), Some(29)), filled(1972, 2, 29));
    // Where the month is there and the day is not, the last day of that month stands in.
    assert_eq!(place(None, Some(2), None), filled(1972, 2, 29));
    assert_eq!(place(None, Some(4), None), filled(1972, 4, 30));
    assert_eq!(place(Some(2001), Some(2), None), filled(2001, 2, 28));
    assert_eq!(place(Some(2000), Some(2), None), filled(2000, 2, 29));
    assert_eq!(place(Some(2001), None, None), filled(2001, 12, 31));
    assert_eq!(place(Some(i32::MAX.into()), None, None), filled(i32::MAX.into(), 12, 31));
}

#[test]
fn a_value_is_no_larger_than_two_words() {
    assert_eq!(size_of::<Moment>(), 16);
    assert_eq!(size_of::<Moment<TimezoneOffset>>(), 16);
}

#[test]
fn the_seconds_decide_the_order_and_then_the_nanoseconds() {
    let places = [-86_400, -1, 0, 1, 67_768_038_369_129_599]
        .into_iter()
        .flat_map(|seconds| [0, 1, 999_999_999].map(|nanosecond| (seconds, nanosecond)));
    let places = places.collect::<Vec<_>>();
    for timezone_offset in [None, Some(TimezoneOffset::UTC)] {
        for (one, (seconds, nanosecond)) in places.iter().copied().enumerate() {
            for (other, (other_seconds, other_nanosecond)) in places.iter().copied().enumerate() {
                let moment = Moment {
                    seconds,
                    nanosecond,
                    timezone_offset,
                };
                let behind = Moment {
                    seconds: other_seconds,
                    nanosecond: other_nanosecond,
                    timezone_offset,
                };
                // The places are in ascending order, so their indices have the same one.
                assert_eq!(moment.order(behind), Some(one.cmp(&other)), "{one} and {other}");
                assert_eq!(moment.total_order(behind), one.cmp(&other), "{one} and {other}");
                assert_eq!(moment.is_equal(behind), one == other, "{one} and {other}");
                let with_offset = |moment: Moment| Moment {
                    seconds: moment.seconds,
                    nanosecond: moment.nanosecond,
                    timezone_offset: TimezoneOffset::UTC,
                };
                assert_eq!(with_offset(moment).order_of_instants(with_offset(behind)), one.cmp(&other), "{one} and {other}");
            }
        }
    }
}
