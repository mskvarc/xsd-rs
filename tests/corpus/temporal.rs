//! The vectors of the dates, the times and the durations, run against the crate.

use crate::{
    collection::Collection,
    ordered::{assert_derived_vectors, assert_vectors},
    rulings::Rulings,
};
use xsd_rs::temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration};

#[test]
fn every_vector_of_a_date_or_a_time_passes_or_is_ruled() {
    let (collection, rulings) = (Collection::load().unwrap(), Rulings::load().unwrap());
    let reports = [
        assert_vectors::<DateTime>(&collection, &rulings, 1_500),
        assert_derived_vectors::<DateTimeStamp, DateTime>(&collection, &rulings, 1_500),
        assert_vectors::<Date>(&collection, &rulings, 1_500),
        assert_vectors::<Time>(&collection, &rulings, 700),
        assert_vectors::<GYearMonth>(&collection, &rulings, 700),
        assert_vectors::<GYear>(&collection, &rulings, 700),
        assert_vectors::<GMonthDay>(&collection, &rulings, 700),
        assert_vectors::<GDay>(&collection, &rulings, 700),
        assert_vectors::<GMonth>(&collection, &rulings, 700),
    ];
    // One source asks for the canonical representation of a time with ten fraction digits.
    assert_eq!(reports.iter().map(|report| report.unanswered).sum::<usize>(), 1);
}

#[test]
fn every_vector_of_a_duration_passes_or_is_ruled() {
    let (collection, rulings) = (Collection::load().unwrap(), Rulings::load().unwrap());
    let reports = [
        assert_vectors::<Duration>(&collection, &rulings, 1_500),
        assert_derived_vectors::<YearMonthDuration, Duration>(&collection, &rulings, 1_000),
        assert_derived_vectors::<DayTimeDuration, Duration>(&collection, &rulings, 900),
    ];
    assert_eq!(reports.iter().map(|report| report.unanswered).sum::<usize>(), 0);
}
