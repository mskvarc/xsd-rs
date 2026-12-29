//! `BigInt`, in each version of `num-bigint` that has a feature.

/// Writes the tests for each version, by the feature, the name of the module and that of the crate.
macro_rules! big_int {
    ($($feature:literal, $version:ident, $package:ident;)*) => {
        $(
            #[cfg(feature = $feature)]
            mod $version {
                use crate::expectations::read;
                use $package::BigInt;
                use xsd_rs::numeric::Integer;

                #[test]
                fn iop_1_an_integer_is_the_same_number_as_a_big_int() {
                    let two = BigInt::from(2);
                    let cases = [
                        ("0", BigInt::ZERO),
                        ("-0", BigInt::ZERO),
                        ("-1", BigInt::from(-1)),
                        ("+0100", BigInt::from(100)),
                        ("4294967296", two.pow(32)),
                        ("18446744073709551616", two.pow(64)),
                        ("-79228162514264337593543950336", -two.pow(96)),
                        ("340282366920938463463374607431768211455", two.pow(128) - 1),
                        ("-340282366920938463463374607431768211456", -two.pow(128)),
                    ];
                    for (literal, number) in cases {
                        let value = read::<Integer>(literal);
                        assert_eq!(BigInt::from(&value), number, "{literal}");
                        assert_eq!(Integer::from(&number), value, "{literal}");
                        assert_eq!((BigInt::from(value.clone()), Integer::from(number.clone())), (number, value), "{literal}");
                    }
                }

                #[test]
                fn iop_6_a_long_integer_is_the_same_as_a_big_int() {
                    for exponent in [999_u32, 1000, 1001, 5003, 30_011] {
                        // Ten to a power minus one has nines alone, and seven more has a carry through all of them.
                        let power = BigInt::from(10).pow(exponent);
                        let nines = "9".repeat(exponent.try_into().unwrap());
                        assert_eq!(BigInt::from(read::<Integer>(&nines)), &power - 1_u32);
                        let above = format!("-1{:0>1$}", 6, nines.len());
                        assert_eq!(BigInt::from(read::<Integer>(&above)), -(&power + 6_u32));
                        assert_eq!(Integer::from(&power - 1_u32), read(&nines));
                        assert_eq!(Integer::from(-(power + 6_u32)), read(&above));
                    }
                }
            }
        )*
    };
}

big_int! {
    "num-bigint-0_4", version_0_4, num_bigint;
    "num-bigint-0_5", version_0_5, num_bigint_0_5;
}
