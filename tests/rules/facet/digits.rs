//! `totalDigits` and `fractionDigits`.

use crate::facet::{assert_breaks, assert_refused_by, assert_valid, built, refusal};
use xsd_rs::{
    Datatype,
    definition::DefinitionErrorKind::{self, FacetConflict, FacetFixed, FacetTooWide},
    facet::FacetKind,
};

#[test]
fn dig_1_a_value_has_at_most_so_many_digits() {
    let three = built(Datatype::Decimal.restrict().total_digits(3));
    assert_valid(&three, &["0", "999", "-999", "99.9", "0.999", "0.001", "-.123", "100"]);
    assert_refused_by(&three, FacetKind::TotalDigits, &["1000", "99.99", "0.0001", "1234", "-0.1234"]);
    let long = built(Datatype::Integer.restrict().total_digits(50));
    let nines = "9".repeat(50);
    assert_valid(&long, &[&nines, &format!("-{nines}")]);
    assert_refused_by(&long, FacetKind::TotalDigits, &[&format!("1{}", "0".repeat(50))]);
    // The value of the facet is a positive integer.
    let error = refusal(Datatype::Decimal.restrict().total_digits(0));
    assert_eq!((error.kind(), error.facet()), (DefinitionErrorKind::FacetValue, Some(FacetKind::TotalDigits)));
    assert_eq!(
        error.to_string(),
        "the facet totalDigits of a restriction of xs:decimal is refused, because every number has a digit"
    );
}

#[test]
fn dig_2_a_value_has_at_most_so_many_digits_behind_the_point() {
    let two = built(Datatype::Decimal.restrict().fraction_digits(2));
    assert_valid(&two, &["0", "123456789", "-1.25", ".5", "0.01"]);
    assert_refused_by(&two, FacetKind::FractionDigits, &["0.001", "-1.255", ".125"]);
    let none = built(Datatype::Decimal.restrict().fraction_digits(0));
    assert_valid(&none, &["7", "7.000"]);
    assert_refused_by(&none, FacetKind::FractionDigits, &["7.5"]);
    let many = format!("0.{}1", "0".repeat(99));
    assert_valid(&built(Datatype::Decimal.restrict().fraction_digits(100)), &[&many]);
    assert_refused_by(&built(Datatype::Decimal.restrict().fraction_digits(99)), FacetKind::FractionDigits, &[&many]);
}

#[test]
fn dig_3_zeros_that_change_nothing_are_not_counted() {
    let price = built(Datatype::Decimal.restrict().total_digits(3).fraction_digits(1));
    assert_valid(&price, &["+0012.50", "000999", "12.5000000", "0.0", "-000.10"]);
    assert_refused_by(&price, FacetKind::TotalDigits, &["12.55", "1000.0"]);
    assert_refused_by(&price, FacetKind::FractionDigits, &["1.25"]);
}

#[test]
fn dig_4_digits_behind_the_point_are_digits() {
    let code = "fractionDigits-totalDigits";
    let decimal = Datatype::Decimal;
    assert_breaks(
        code,
        FacetConflict,
        FacetKind::FractionDigits,
        decimal.restrict().total_digits(2).fraction_digits(3),
    );
    let base = built(decimal.restrict().fraction_digits(3));
    assert_breaks(code, FacetConflict, FacetKind::TotalDigits, base.restrict().total_digits(2));
    assert_valid(&built(base.restrict().total_digits(3)), &["0.125"]);
}

#[test]
fn dig_5_neither_number_grows() {
    let base = built(Datatype::Decimal.restrict().total_digits(5).fraction_digits(2));
    let code = "totalDigits-valid-restriction";
    assert_breaks(code, FacetTooWide, FacetKind::TotalDigits, base.restrict().total_digits(6));
    let code = "fractionDigits-valid-restriction";
    assert_breaks(code, FacetTooWide, FacetKind::FractionDigits, base.restrict().fraction_digits(3));
    let narrow = built(base.restrict().total_digits(4).fraction_digits(1));
    assert_eq!((narrow.facets().total_digits(), narrow.facets().fraction_digits()), (Some(4), Some(1)));
    assert_eq!(built(base.restrict().total_digits(5)).facets().fraction_digits(), Some(2));
}

#[test]
fn dig_6_an_integer_has_no_digit_behind_the_point() {
    for datatype in Datatype::all()
        .into_iter()
        .filter(|datatype| *datatype == Datatype::Integer || datatype.is_derived_from(Datatype::Integer))
    {
        let facets = datatype.facets();
        assert_eq!(facets.fraction_digits(), Some(0), "{datatype}");
        assert!(facets.is_fixed(FacetKind::FractionDigits), "{datatype}");
        assert!(datatype.restrict().fraction_digits(0).build().is_ok(), "{datatype}");
        let error = refusal(datatype.restrict().fraction_digits(1));
        assert_eq!((error.kind(), error.facet()), (FacetFixed, Some(FacetKind::FractionDigits)), "{datatype}");
    }
}
