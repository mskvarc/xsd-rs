//! The fundamental facets of a definition.

use crate::{
    definition::{list_of, union_of},
    facet::{built, datatypes},
};
use xsd_rs::{
    Datatype,
    SimpleType,
    facet::{Cardinality, ExplicitTimezone, Ordered, WhiteSpace},
};

/// Asserts that the datatype has finitely many values, as far as its facets tell, or not.
#[track_caller]
fn assert_finite(simple_type: &SimpleType, is_finite: bool) {
    let expected = if is_finite { Cardinality::Finite } else { Cardinality::CountablyInfinite };
    assert_eq!(simple_type.cardinality(), Some(expected), "{simple_type:?}");
}

/// The union of no member types.
fn empty() -> SimpleType {
    union_of::<Datatype>([])
}

#[test]
fn ffc_1_the_order_is_that_of_the_base_type_or_of_all_basic_members() {
    for datatype in datatypes() {
        assert_eq!(built(datatype.restrict().pattern(".*")).ordered(), datatype.ordered(), "{datatype}");
        if datatype.item_type().is_none() {
            assert_eq!(list_of_any(datatype).ordered(), Some(Ordered::False), "{datatype}");
        }
    }
    let ordered = |member_types: &[Datatype]| union_of(member_types.iter().copied()).ordered();
    // One primitive datatype gives its own order.
    assert_eq!(ordered(&[Datatype::Byte, Datatype::Decimal]), Some(Ordered::Total));
    assert_eq!(ordered(&[Datatype::DateTime, Datatype::DateTimeStamp]), Some(Ordered::Partial));
    assert_eq!(ordered(&[Datatype::Token, Datatype::Language]), Some(Ordered::False));
    // Several of them without an order have none together, and every other union has a partial one.
    assert_eq!(ordered(&[Datatype::Token, Datatype::Boolean, Datatype::NmTokens]), Some(Ordered::False));
    assert_eq!(ordered(&[Datatype::Integer, Datatype::Double]), Some(Ordered::Partial));
    assert_eq!(ordered(&[Datatype::Integer, Datatype::Token]), Some(Ordered::Partial));
    // The basic members of a union in a union count, and a list of numbers is no number.
    let numbers = union_of([union_of([Datatype::Byte, Datatype::Long]), union_of([Datatype::Decimal])]);
    assert_eq!(numbers.ordered(), Some(Ordered::Total));
    assert_eq!(
        union_of([list_of(Datatype::Integer), Datatype::Integer.into()]).ordered(),
        Some(Ordered::Partial)
    );
    assert_eq!(built(numbers.restrict().pattern("[0-9]")).ordered(), Some(Ordered::Total));
}

/// The list of a datatype, or of the names in place of `xs:NOTATION`, which no list can have.
fn list_of_any(datatype: Datatype) -> SimpleType {
    list_of(if datatype == Datatype::Notation { Datatype::QName } else { datatype })
}

#[test]
fn ffc_2_a_datatype_is_bounded_by_a_facet_on_each_side() {
    let integer = || Datatype::Integer.restrict();
    for (restriction, bounded) in [
        (integer().min_inclusive(1), false),
        (integer().max_exclusive(1), false),
        (integer().min_inclusive(1).max_inclusive(2), true),
        (integer().min_exclusive(1).max_exclusive(5), true),
        (Datatype::NonNegativeInteger.restrict().max_exclusive(5), true),
        (Datatype::Byte.restrict().pattern("[0-9]"), true),
        // The text of the Recommendation asks the facets alone, although the primitive datatype is bounded.
        (Datatype::Double.restrict().pattern("[0-9]"), false),
        (Datatype::Date.restrict().min_inclusive("2002-01-01").max_inclusive("2002-12-31"), true),
    ] {
        assert_eq!(built(restriction.clone()).bounded(), Some(bounded), "{restriction:?}");
    }
    // A built-in datatype under another name is a restriction without facets, so the same clause decides.
    for (datatype, bounded) in [
        (Datatype::Double, false),
        (Datatype::Float, false),
        (Datatype::Byte, true),
        (Datatype::Integer, false),
    ] {
        let named = SimpleType::from(datatype).named("", "name").unwrap();
        assert_eq!(
            (named.bounded(), built(datatype.restrict()).bounded()),
            (Some(bounded), Some(bounded)),
            "{datatype}"
        );
    }
    assert_eq!(built(list_of(Datatype::Byte).restrict().length(1)).bounded(), Some(false));
    assert_eq!(union_of([Datatype::Byte, Datatype::UnsignedByte]).bounded(), Some(true));
    assert_eq!(union_of([Datatype::Byte, Datatype::Integer]).bounded(), Some(false));
    assert_eq!(union_of([Datatype::Float, Datatype::Double]).bounded(), Some(false));
    assert_eq!(union_of([Datatype::Double]).bounded(), Some(true));
}

#[test]
fn ffc_3_facets_make_a_datatype_finite() {
    let finite = |restriction, is_finite| assert_finite(&built(restriction), is_finite);
    finite(Datatype::Byte.restrict().pattern("1"), true);
    finite(Datatype::Boolean.restrict().pattern("1"), true);
    finite(Datatype::Token.restrict().length(1), true);
    finite(Datatype::Token.restrict().max_length(1), true);
    finite(Datatype::Token.restrict().min_length(1), false);
    finite(Datatype::Token.restrict().pattern("a").enumeration(["a"]), false);
    finite(Datatype::Decimal.restrict().total_digits(1), true);
    finite(Datatype::Decimal.restrict().fraction_digits(1), false);
    let range = || Datatype::Decimal.restrict().min_inclusive(0).max_exclusive(1);
    finite(range(), false);
    finite(range().fraction_digits(1), true);
    finite(Datatype::Integer.restrict().min_exclusive(0).max_inclusive(9), true);
    finite(Datatype::Integer.restrict().min_exclusive(0), false);
    finite(Datatype::DateTime.restrict().explicit_timezone(ExplicitTimezone::Required), false);
    let times = Datatype::Time.restrict().min_inclusive("01:00:00").max_inclusive("02:00:00");
    finite(times, false);
    finite(Datatype::Duration.restrict().min_inclusive("P1D").max_inclusive("P2D"), false);

    let bytes = list_of(Datatype::Byte);
    assert_finite(&bytes, false);
    finite(bytes.restrict().length(2), true);
    finite(bytes.restrict().max_length(2), false);
    finite(bytes.restrict().min_length(1).max_length(2), true);
    finite(list_of(Datatype::Integer).restrict().length(2), false);
    assert_finite(&union_of([Datatype::Byte, Datatype::Boolean]), true);
    assert_finite(&union_of([Datatype::Byte, Datatype::Integer]), false);
}

#[test]
fn g_4_two_bounds_make_a_date_or_a_part_of_one_finite() {
    for (datatype, first, last) in [
        (Datatype::Date, "2002-01-01", "2002-12-31"),
        (Datatype::GYearMonth, "2002-01", "2002-12"),
        (Datatype::GYear, "2001", "2002"),
        (Datatype::GMonthDay, "--01-01", "--12-31"),
        (Datatype::GDay, "---01", "---31"),
        (Datatype::GMonth, "--01", "--12"),
    ] {
        assert_finite(&built(datatype.restrict().min_inclusive(first).max_inclusive(last)), true);
        assert_finite(&built(datatype.restrict().min_exclusive(first).max_exclusive(last)), true);
        assert_finite(&built(datatype.restrict().min_inclusive(first)), false);
        assert_finite(&built(datatype.restrict().max_exclusive(last)), false);
    }
}

#[test]
fn ffc_4_a_datatype_is_numeric_when_its_values_are_numbers() {
    for datatype in datatypes() {
        assert_eq!(built(datatype.restrict().pattern("1")).numeric(), datatype.numeric(), "{datatype}");
        if datatype.item_type().is_none() {
            assert_eq!(list_of_any(datatype).numeric(), Some(false), "{datatype}");
        }
    }
    assert_eq!(union_of([Datatype::Byte, Datatype::Double]).numeric(), Some(true));
    assert_eq!(union_of([Datatype::Byte, Datatype::Duration]).numeric(), Some(false));
}

#[test]
fn ffc_5_the_clauses_are_read_literally_for_a_union_of_nothing() {
    for union in [empty(), union_of([empty()]), built(empty().restrict().pattern("a"))] {
        assert_eq!(
            (union.ordered(), union.bounded(), union.numeric()),
            (Some(Ordered::False), Some(true), Some(true))
        );
        assert_finite(&union, true);
    }
    // It adds no basic member to another union.
    let union = union_of([empty(), Datatype::Integer.into()]);
    assert_eq!(union.ordered(), Some(Ordered::Total));
}

#[test]
fn list_11_no_list_has_an_order() {
    for list in [list_of(Datatype::Integer), built(list_of(Datatype::Double).restrict().length(1))] {
        assert_eq!(
            (list.ordered(), list.bounded(), list.numeric()),
            (Some(Ordered::False), Some(false), Some(false))
        );
        assert_eq!(list.facets().white_space(), Some(WhiteSpace::Collapse));
    }
    let numbers = list_of(Datatype::Integer);
    let (one, two) = (numbers.parse("1 1").unwrap(), numbers.parse("2 2").unwrap());
    assert_eq!(one.partial_cmp(&two), None);
}
