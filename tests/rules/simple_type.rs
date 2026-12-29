//! The handles of datatypes.

use std::mem::size_of;
use xsd_rs::{
    Datatype,
    Primitive,
    SimpleType,
    facet::{Cardinality, FacetKind, Ordered, Variety, WhiteSpace},
    literal::Lexical,
};

/// The three built-in lists, with the datatype of their items.
const LISTS: [(Datatype, Datatype); 3] = [
    (Datatype::NmTokens, Datatype::NmToken),
    (Datatype::IdRefs, Datatype::IdRef),
    (Datatype::Entities, Datatype::Entity),
];

#[test]
fn type_1_a_handle_of_a_built_in_datatype_is_small() {
    assert!(size_of::<SimpleType>() <= 2 * size_of::<usize>());
    for datatype in Datatype::all() {
        let handle = SimpleType::from(datatype);
        assert_eq!(handle.clone(), handle);
        assert_eq!(SimpleType::from(&handle), handle);
    }
}

#[test]
fn type_2_a_built_in_datatype_has_an_expanded_name() {
    for datatype in Datatype::all() {
        let name = SimpleType::from(datatype).expanded_name().unwrap();
        assert_eq!(
            (name.namespace(), name.local_part()),
            (Some("http://www.w3.org/2001/XMLSchema"), datatype.name())
        );
        assert_eq!(Datatype::from_expanded_name(name.namespace().unwrap(), name.local_part()), Some(datatype));
    }
    for (list, _) in LISTS {
        assert_eq!(SimpleType::from(list).base_type().unwrap().expanded_name(), None);
    }
}

#[test]
fn type_3_a_handle_answers_with_handles() {
    for datatype in Datatype::all().into_iter().filter(|datatype| datatype.item_type().is_none()) {
        let handle = SimpleType::from(datatype);
        assert_eq!(handle.base_type(), datatype.base_type().map(SimpleType::from), "{datatype}");
        assert_eq!(handle.item_type(), None, "{datatype}");
        assert!(handle.member_types().is_empty(), "{datatype}");
    }
}

#[test]
fn type_3_the_base_type_of_a_built_in_list_is_a_list_without_a_name() {
    for (list, item_type) in LISTS {
        let restriction = SimpleType::from(list);
        let base_type = restriction.base_type().unwrap();
        for handle in [&restriction, &base_type] {
            assert_eq!(handle.item_type(), Some(SimpleType::from(item_type)));
            assert_eq!((handle.variety(), handle.primitive()), (Some(Variety::List), None));
            assert_eq!(
                (handle.ordered(), handle.bounded(), handle.numeric()),
                (Some(Ordered::False), Some(false), Some(false))
            );
            assert_eq!(handle.cardinality(), Some(Cardinality::CountablyInfinite));
            assert_eq!(handle.facets().white_space(), Some(WhiteSpace::Collapse));
            assert!(handle.facets().is_fixed(FacetKind::WhiteSpace));
        }
        assert_eq!(base_type.base_type(), Some(SimpleType::from(Datatype::AnySimpleType)));
    }
}

#[test]
fn type_4_the_nearest_built_in_datatype_is_the_datatype_itself_or_above_it() {
    for datatype in Datatype::all() {
        assert_eq!(SimpleType::from(datatype).nearest_built_in(), datatype);
    }
    let base_type = SimpleType::from(Datatype::NmTokens).base_type().unwrap();
    assert_eq!(base_type.nearest_built_in(), Datatype::AnySimpleType);
}

#[test]
fn type_5_handles_are_equal_when_they_name_one_datatype() {
    let handles = Datatype::all().map(SimpleType::from);
    for (index, handle) in handles.iter().enumerate() {
        for (other_index, datatype) in Datatype::all().into_iter().enumerate() {
            let is_same = index == other_index;
            assert_eq!(
                (*handle == handles[other_index], *handle == datatype, datatype == *handle),
                (is_same, is_same, is_same)
            );
        }
    }
    let base_types = LISTS.map(|(list, _)| SimpleType::from(list).base_type().unwrap());
    for (index, base_type) in base_types.iter().enumerate() {
        assert_eq!(base_types.iter().position(|other| other == base_type), Some(index));
        assert_eq!(SimpleType::from(LISTS[index].0).base_type().as_ref(), Some(base_type));
        assert_ne!(*base_type, Datatype::AnySimpleType);
        assert_ne!(*base_type, LISTS[index].0);
    }
}

#[test]
fn type_6_a_handle_is_written_with_its_name_or_a_description() {
    for datatype in Datatype::all() {
        assert_eq!(SimpleType::from(datatype).to_string(), format!("xs:{}", datatype.name()));
    }
    let base_type = SimpleType::from(Datatype::IdRefs).base_type().unwrap();
    assert_eq!(base_type.to_string(), "list of xs:IDREF");
    let error = Lexical::<bool>::new("yes").unwrap_err();
    assert!(error.to_string().starts_with("not an xs:boolean at byte 0, because "), "{error}");
}

#[test]
fn a_width_and_a_fill_apply_to_the_text_of_a_datatype() {
    let handle = SimpleType::from(Datatype::Date);
    assert_eq!(
        format!("[{0:9}] [{0:>9}] [{0:*^9}] [{0:2}]", Datatype::Date),
        "[xs:date  ] [  xs:date] [*xs:date*] [xs:date]"
    );
    assert_eq!(
        format!("[{0:9}] [{0:>9}] [{0:*^9}] [{0:.2}]", Primitive::Date),
        "[xs:date  ] [  xs:date] [*xs:date*] [xs:date]"
    );
    assert_eq!(
        format!("[{handle:9}] [{handle:>9}] [{handle:*^9}] [{handle:.2}]"),
        "[xs:date  ] [  xs:date] [*xs:date*] [xs:date]"
    );
    let list = SimpleType::from(Datatype::IdRefs).base_type().unwrap();
    assert_eq!(format!("[{list:>17}]"), "[ list of xs:IDREF]");
}

#[test]
fn type_8_a_handle_of_a_built_in_datatype_is_derived_from_what_the_datatype_is() {
    for datatype in Datatype::all() {
        let handle = SimpleType::from(datatype);
        for other in Datatype::all() {
            assert_eq!(handle.is_derived_from(other), datatype.is_derived_from(other), "{datatype} and {other}");
        }
    }
    // The list without a name lies between a built-in list and `xs:anySimpleType`.
    for (list, item_type) in LISTS {
        let base_type = SimpleType::from(list).base_type().unwrap();
        assert!(SimpleType::from(list).is_derived_from(&base_type), "{list}");
        assert!(
            base_type.is_derived_from(Datatype::AnySimpleType) && !base_type.is_derived_from(&base_type),
            "{list}"
        );
        assert!(!base_type.is_derived_from(list) && !base_type.is_derived_from(item_type), "{list}");
    }
}
