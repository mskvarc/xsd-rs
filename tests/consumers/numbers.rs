//! Exact decimals on their way to a database.

use crate::Outcome;
use bigdecimal::BigDecimal;
use xsd_rs::numeric::Decimal;

/// A price is read without rounding, compared, and handed over as a `BigDecimal`.
pub(crate) fn a_price_goes_to_a_database() -> Outcome {
    let price: Decimal = xsd_rs::parse("12.50")?;
    let limit = Decimal::from(20);
    assert!(price < limit);
    assert_eq!(price, xsd_rs::parse("12.5")?);

    let column = BigDecimal::from(&price);
    assert_eq!(column, BigDecimal::new(125.into(), 1));
    assert_eq!(Decimal::try_from(column)?, price);
    Ok(())
}
