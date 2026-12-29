//! The floating-point number that is nearest to a decimal.

use crate::numeric::{Decimal, decimal::form::Form};
use core::{
    ops::Neg,
    str::{self, FromStr},
};

impl Decimal {
    /// The nearest `f64`. Of two that are equally near, it's the one with an even significand.
    ///
    /// This is a method and not a `From`, because it rounds. A number beyond the largest `f64` becomes infinity and one
    /// too close to zero becomes zero, both with the sign of the number, as in a literal of `xs:double`. Nothing is
    /// allocated, and the time is linear in the number of digits.
    ///
    /// ```
    /// use xsd_rs::numeric::{Decimal, Double};
    ///
    /// let price: Decimal = xsd_rs::parse("0.1")?;
    /// assert_eq!(price.to_f64_nearest(), 0.1);
    /// assert_eq!(Double::new(price.to_f64_nearest()).to_string(), "1.0E-1");
    ///
    /// // No `f64` lies between 2^53 and 2^53 + 2.
    /// let count = Decimal::from(9_007_199_254_740_993_i64);
    /// assert_eq!(count.to_f64_nearest(), 9_007_199_254_740_992.0);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("as_f64", "to_f64"))]
    #[must_use]
    pub fn to_f64_nearest(&self) -> f64 {
        // The parser of Rust reads every canonical text, so the answer is never NaN, which stands for no number.
        self.nearest().unwrap_or(f64::NAN)
    }

    /// The value of a floating-point type of Rust that is nearest to the number, as [`to_f64_nearest`](Decimal::to_f64_nearest)
    /// describes it.
    ///
    /// `None` never happens, because the parser of Rust reads every canonical text.
    pub(crate) fn nearest<F: FromStr + Neg<Output = F>>(&self) -> Option<F> {
        let small;
        let text = match &self.value {
            Form::Small(value) => {
                small = value.magnitude();
                small.as_str().as_bytes()
            }
            Form::Large(value) => value.magnitude(),
        };
        let magnitude = str::from_utf8(text).ok()?.parse::<F>().ok()?;
        Some(if self.is_negative() { -magnitude } else { magnitude })
    }
}
