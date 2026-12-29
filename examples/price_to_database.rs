//! How do I hand an exact price to a database?
//!
//! Many database crates take a `BigDecimal` for a `NUMERIC` column. With the feature `bigdecimal-0_4`, a `Decimal` becomes
//! one without losing a digit.
//!
//! Don't go through an `f64`. It rounds, and large amounts are then a cent off. A number that comes back from a database
//! can also have an exponent, and written out it can have billions of zeros. So the way back is a `try_from`.

use bigdecimal::BigDecimal;
use std::error::Error;
use xsd_rs::numeric::Decimal;

/// Returns the price for the column, or `None` if it is above the limit.
fn column(price: &str, limit: &Decimal) -> Result<Option<BigDecimal>, xsd_rs::Error> {
    let price: Decimal = xsd_rs::parse(price)?;
    Ok((price <= *limit).then(|| BigDecimal::from(price)))
}

fn main() -> Result<(), Box<dyn Error>> {
    // The number 1000.00, given as its digits and the number of decimal places.
    let limit = Decimal::new(100_000, 2)?;
    assert_eq!(column("+0012.50", &limit)?, Some(BigDecimal::new(125.into(), 1)));
    assert_eq!(column("1000.00", &limit)?, Some(1000.into()));
    assert_eq!(column("1000.0000000000000000000000000001", &limit)?, None);

    // `xs:decimal` has no exponent and no comma.
    assert!(column("1e3", &limit).is_err() && column("12,50", &limit).is_err());

    // The nearest float of this amount is a cent more.
    let amount: Decimal = xsd_rs::parse("90071992547409.93")?;
    assert_eq!(amount.to_f64_nearest(), 90_071_992_547_409.94);
    let exact = BigDecimal::from(amount.clone());
    assert_eq!(exact.to_string(), "90071992547409.93");
    println!("{exact}");

    // Back from the database.
    assert_eq!(Decimal::try_from(exact)?, amount);
    assert_eq!(Decimal::try_from(BigDecimal::new(1.into(), -3))?.to_string(), "1000");
    let tiny = BigDecimal::new(1.into(), 4_000_000_000);
    assert!(Decimal::try_from(tiny).is_err_and(|error| !error.is_violation()));
    Ok(())
}
