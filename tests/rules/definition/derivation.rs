//! Which datatype a definition is derived from.

#[cfg(feature = "patterns")]
use crate::definition::{list_of, union_of};
use crate::facet::built;
use xsd_rs::Datatype;

#[test]
fn type_8_a_restriction_is_derived_from_each_base_type_above_it() {
    let percentage = built(Datatype::UnsignedByte.restrict().max_inclusive(100));
    let discount = built(percentage.restrict().max_inclusive(50));
    let named = discount.named("http://example.org/", "discount").unwrap();
    for datatype in Datatype::all() {
        let is_above = datatype == Datatype::UnsignedByte || Datatype::UnsignedByte.is_derived_from(datatype);
        assert_eq!(percentage.is_derived_from(datatype), is_above, "{datatype}");
        assert_eq!(discount.is_derived_from(datatype), is_above, "{datatype}");
    }
    assert!(discount.is_derived_from(&percentage) && named.is_derived_from(&percentage));
    assert!(!percentage.is_derived_from(&discount));
    assert!(!percentage.is_derived_from(&percentage) && !discount.is_derived_from(&discount));
    // The same definition once more is another datatype.
    let other = built(Datatype::UnsignedByte.restrict().max_inclusive(100));
    assert!(!discount.is_derived_from(other));
}

#[cfg(feature = "patterns")]
#[test]
fn type_8_a_list_and_a_union_are_derived_from_no_item_type_and_no_member_type() {
    let percentage = built(Datatype::Integer.restrict().max_inclusive(100));
    for made in [list_of(&percentage), union_of([&percentage])] {
        assert!(made.is_derived_from(Datatype::AnySimpleType), "{made}");
        for datatype in [Datatype::AnyAtomicType, Datatype::Integer] {
            assert!(!made.is_derived_from(datatype), "{made} and {datatype}");
        }
        assert!(!made.is_derived_from(&percentage), "{made}");
        let shorter = built(made.restrict().pattern(".*"));
        assert!(shorter.is_derived_from(&made) && shorter.is_derived_from(Datatype::AnySimpleType), "{made}");
    }
}
