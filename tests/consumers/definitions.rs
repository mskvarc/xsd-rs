//! Datatypes that a program defines, and what a user reads when a text is refused.

use crate::Outcome;
use xsd_rs::{Context, Datatype, SimpleType, definition::DefinitionError, error::ErrorKind, facet::FacetKind, name::QName, temporal::YearMonthDuration};

/// The datatypes of an order form.
struct OrderForm {
    /// A whole number from 0 to 100.
    percentage: SimpleType,
    /// Five digits.
    postcode: SimpleType,
    /// Any number of percentages.
    percentages: SimpleType,
    /// A percentage or the word "unknown".
    discount: SimpleType,
}

impl OrderForm {
    /// Defines the datatypes.
    fn new() -> Result<OrderForm, DefinitionError> {
        let percentage = Datatype::Integer.restrict().min_inclusive(0).max_inclusive(100).build()?;
        let unknown = Datatype::Token.restrict().enumeration(["unknown"]).build()?;
        Ok(OrderForm {
            postcode: Datatype::Token.restrict().pattern("[0-9]{5}").build()?,
            percentages: SimpleType::list_of(&percentage)?,
            discount: SimpleType::union_of([&percentage, &unknown])?,
            percentage,
        })
    }
}

/// A refusal says which facet or which item is at fault.
pub(crate) fn a_refusal_is_explained_to_a_user() -> Outcome {
    let form = OrderForm::new()?;

    let Err(error) = form.percentage.validate("101") else {
        return Err("101 is accepted".into());
    };
    let help = match error.facet() {
        Some(FacetKind::MinInclusive) => "at least 0",
        Some(FacetKind::MaxInclusive) => "at most 100",
        Some(_) | None => "a whole number",
    };
    assert_eq!(help, "at most 100");

    let refused = form.postcode.validate("1011").map_err(|error| error.facet());
    assert_eq!(refused, Err(Some(FacetKind::Pattern)));

    let Err(error) = form.percentages.validate("10 25 165") else {
        return Err("165 is accepted".into());
    };
    assert_eq!((error.item_range(), error.simple_type()), (Some(6..9), &form.percentage));

    assert_eq!(form.discount.parse("unknown")?.to_string(), "unknown");
    let Err(error) = form.discount.validate("none") else {
        return Err("none is accepted".into());
    };
    assert_eq!(error.simple_type(), &form.discount);

    let named = form.percentage.named("http://example.org/", "percentage")?;
    let Err(error) = named.validate("many") else {
        return Err("many is accepted".into());
    };
    assert!(error.to_string().contains("{http://example.org/}percentage"));
    assert_eq!(form.percentage.expanded_name(), None);
    assert_eq!(named.expanded_name(), Some(QName::new("http://example.org/", "percentage")?));

    let local = form.percentage.named("", "percentage")?;
    assert_eq!(local.expanded_name(), Some(QName::new("", "percentage")?));
    Ok(())
}

/// A test in XPath sees the value as `$value`, and the items of a list as a sequence.
pub(crate) fn a_value_passes_an_assertion() -> Outcome {
    let odd = Datatype::Integer.restrict().assertion("$value mod 2 != 0").build()?;
    assert!(odd.validate("7").is_ok());
    let refused = odd.validate("8").map_err(|error| (error.kind(), error.facet()));
    assert_eq!(refused, Err((ErrorKind::Facet, Some(FacetKind::Assertions))));

    let pairs = SimpleType::list_of(Datatype::Double)?.restrict().assertion("count($value) mod 2 = 0").build()?;
    assert!(pairs.validate("48.1 11.5 52.5 13.4").is_ok());
    assert!(pairs.validate("48.1 11.5 52.5").is_err());
    Ok(())
}

/// Bounds and enumerated values are given as values of Rust and of the crate, a name and an infinity among them.
pub(crate) fn a_definition_is_made_from_values() -> Outcome {
    let red = QName::new("http://example.org/", "red")?;
    let warning = Datatype::QName.restrict().enumeration([red]).build()?;
    let document = Context::new().default_namespace("http://example.org/");
    assert!(warning.validate_in("red", &document).is_ok());
    assert!(warning.validate_in("green", &document).is_err());

    let term = Datatype::YearMonthDuration
        .restrict()
        .min_inclusive(YearMonthDuration::from_months(0)?)
        .build()?;
    let shortest = term.facets().min_inclusive().ok_or("the term has no smallest value")?;
    let warranty = Datatype::YearMonthDuration.restrict().min_inclusive(shortest).max_inclusive("P5Y").build()?;
    assert!(warranty.validate("P2Y").is_ok());
    assert!(warranty.validate("-P1M").is_err());

    let sizes = vec![36_u32, 38, 40];
    let size = Datatype::Integer.restrict().enumeration(&sizes).build()?;
    for number in &sizes {
        assert!(size.validate(&number.to_string()).is_ok());
    }
    assert!(size.validate("39").is_err());

    // A table that a user wrote has a fault, and the error says in which row.
    let table = ["38", "40", "4O"];
    let Err(error) = Datatype::Integer.restrict().enumeration(table).build() else {
        return Err("4O is a number".into());
    };
    assert_eq!(error.index().and_then(|index| table.get(index)), Some(&"4O"));

    let finite = Datatype::Double.restrict().max_exclusive(f64::INFINITY).build()?;
    assert!(finite.validate("1e300").is_ok());
    assert!(finite.validate("INF").is_err());
    Ok(())
}

/// A pattern can hide the canonical text of a value, so a literal is asked where the value alone cannot tell.
pub(crate) fn a_price_with_two_digits_keeps_its_value() -> Outcome {
    let price = Datatype::Decimal.restrict().pattern(r"[0-9]+\.[0-9]{2}").build()?;
    let typed = price.parse_typed("12.50")?;
    let answer = price.contains(typed.value());
    assert_eq!(answer.as_ref().map_err(xsd_rs::Error::is_violation), Err(false));
    assert_eq!(answer.map_err(|error| error.kind()), Err(ErrorKind::NoCanonicalForm));

    let negative = Datatype::Decimal.restrict().max_exclusive(0).build()?;
    assert!(!negative.contains(typed.value())?);
    Ok(())
}
