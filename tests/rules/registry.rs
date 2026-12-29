//! The built-in datatypes and their fundamental facets.

use iri_rs::Iri;
use std::collections::BTreeSet;
use xsd_rs::{
    Datatype,
    Primitive,
    SimpleType,
    error::UnknownDatatype,
    facet::{Cardinality, ExplicitTimezone, FacetKind, Ordered, Variety, WhiteSpace},
};

/// One row of the table in `datatypes.md`.
struct Row {
    /// The datatype whose variant the row names.
    datatype: Datatype,
    /// The cells, from the name of the datatype on.
    cells: Vec<String>,
}

impl Row {
    /// The name of the datatype.
    fn name(&self) -> &str {
        &self.cells[0]
    }

    /// The name of the built-in base type. The table has the list without a name in its place, with the base type of
    /// that list.
    fn base_type(&self) -> Option<&str> {
        match self.cells[2].as_str() {
            "(anyType)" => None,
            list if list.starts_with("anonymous list of ") => Some("anySimpleType"),
            name => Some(name),
        }
    }

    /// The name of the datatype of the items of a list.
    fn item_type(&self) -> Option<&str> {
        self.cells[2].strip_prefix("anonymous list of ")?.split(' ').next()
    }

    /// The cell in `column`, or `None` where the table says that the datatype has no such property.
    fn property(&self, column: usize) -> Option<&str> {
        Some(self.cells[column].as_str()).filter(|cell| !matches!(*cell, "absent" | "none"))
    }
}

/// The table, whose variants are found by their `Debug` text.
fn table() -> Vec<Row> {
    let rows = include_str!("datatypes.md")
        .lines()
        .skip_while(|line| !line.starts_with("| XSD name |"))
        .skip(2);
    let rows = rows.take_while(|line| line.starts_with('|')).map(|line| {
        let cells = line
            .trim_matches('|')
            .split('|')
            .map(|cell| cell.trim().trim_matches('`').to_owned())
            .collect::<Vec<_>>();
        let datatype = Datatype::all().into_iter().find(|datatype| format!("{datatype:?}") == cells[1]);
        Row {
            datatype: datatype.unwrap_or_else(|| panic!("no datatype has the variant {}", cells[1])),
            cells,
        }
    });
    rows.collect()
}

/// Asserts the fundamental facets of a datatype with countless values, without an order and without bounds.
pub(crate) fn assert_countless_without_order(datatype: Datatype) {
    assert_eq!((datatype.ordered(), datatype.bounded()), (Some(Ordered::False), Some(false)), "{datatype}");
    assert_eq!(
        (datatype.cardinality(), datatype.numeric()),
        (Some(Cardinality::CountablyInfinite), Some(false)),
        "{datatype}"
    );
}

#[test]
fn ds_1_the_datatypes_are_the_49_of_the_table() {
    let rows = table();
    let count = |is_member: fn(Datatype) -> bool| Datatype::all().into_iter().filter(|datatype| is_member(*datatype)).count();
    assert_eq!(rows.iter().map(|row| row.datatype).collect::<Vec<_>>(), Datatype::all());
    assert_eq!((rows.len(), count(Datatype::is_special), count(Datatype::is_primitive)), (49, 2, 19));
}

#[test]
fn ds_2_an_iri_ends_in_the_name() {
    for row in table() {
        let (datatype, name) = (row.datatype, row.name());
        assert_eq!(datatype.name(), name);
        assert_eq!(datatype.iri(), format!("http://www.w3.org/2001/XMLSchema#{name}").as_str());
        assert_eq!(Datatype::from_iri(datatype.iri()), Some(datatype));
        assert_eq!(Datatype::from_name(name), Some(datatype));
        assert_eq!(datatype.to_string(), format!("xs:{name}"));
    }
    let owned: Iri = "http://www.w3.org/2001/XMLSchema#ID".parse().unwrap();
    assert_eq!(Datatype::from_iri(&owned), Some(Datatype::Id));
}

#[test]
fn ds_20_a_datatype_is_read_from_its_name_with_the_prefix_xs_or_without_one() {
    for row in table() {
        let (datatype, name) = (row.datatype, row.name());
        assert_eq!((name.parse(), format!("xs:{name}").parse()), (Ok(datatype), Ok(datatype)));
        for other in [
            format!("xsd:{name}"),
            format!(":{name}"),
            format!("xs:xs:{name}"),
            format!("xs: {name}"),
            datatype.iri().to_string(),
        ] {
            let error: UnknownDatatype = other.parse::<Datatype>().unwrap_err();
            assert_eq!(error.to_string(), "not the name of a built-in datatype of XML Schema", "{other:?}");
        }
    }
    for text in ["", "xs:", "xs", "XS:date", "xs:Date", "Date", "xs:anyType"] {
        assert!(text.parse::<Datatype>().is_err(), "{text:?}");
    }
}

#[test]
fn ds_2_a_name_is_case_sensitive_and_whole() {
    for name in Datatype::all().map(Datatype::name) {
        for other in [
            name.to_uppercase(),
            name.to_lowercase(),
            format!("{name} "),
            format!("xs:{name}"),
            name.chars().skip(1).collect(),
        ] {
            let expected = Datatype::all().into_iter().find(|datatype| datatype.name() == other);
            assert_eq!(Datatype::from_name(&other), expected, "{other:?}");
        }
    }
    for text in ["", "#", "a", "anyType", "untypedAtomic", "é", "integer\0"] {
        assert_eq!(Datatype::from_name(text), None, "{text:?}");
    }
    for iri in [
        "",
        "date",
        "http://www.w3.org/2001/XMLSchema",
        "http://www.w3.org/2001/XMLSchema#",
        "http://www.w3.org/2001/xmlschema#date",
    ] {
        assert_eq!(Datatype::from_iri(iri), None, "{iri:?}");
    }
}

#[test]
fn ds_3_two_namespaces_name_a_datatype_and_one_has_its_iri() {
    let (namespace, other) = ("http://www.w3.org/2001/XMLSchema", "http://www.w3.org/2001/XMLSchema-datatypes");
    for datatype in Datatype::all() {
        assert_eq!(Datatype::from_expanded_name(namespace, datatype.name()), Some(datatype));
        assert_eq!(Datatype::from_expanded_name(other, datatype.name()), Some(datatype));
        assert_eq!(Datatype::from_expanded_name(format!("{namespace}#"), datatype.name()), None);
        assert_eq!(Datatype::from_expanded_name("", datatype.name()), None);
        assert_eq!(Datatype::from_iri(format!("{other}#{}", datatype.name())), None);
    }
    assert_eq!(Datatype::from_expanded_name(namespace, "Date"), None);
}

#[test]
fn ds_4_every_datatype_but_one_has_a_base_type() {
    for row in table() {
        assert_eq!(row.datatype.base_type().map(Datatype::name), row.base_type(), "{}", row.name());
    }
}

#[test]
fn ds_5_a_datatype_derives_from_the_datatypes_above_it() {
    for datatype in Datatype::all() {
        let mut above = BTreeSet::new();
        let mut next = datatype.base_type();
        while let Some(base_type) = next {
            assert!(above.insert(base_type.name()), "{datatype} is above itself");
            next = base_type.base_type();
        }
        for other in Datatype::all() {
            assert_eq!(datatype.is_derived_from(other), above.contains(other.name()), "{datatype} from {other}");
        }
        assert_eq!(datatype.is_derived_from(Datatype::AnySimpleType), datatype != Datatype::AnySimpleType);
    }
}

#[test]
fn ds_6_a_datatype_is_special_primitive_or_ordinary() {
    let special = [Datatype::AnySimpleType, Datatype::AnyAtomicType];
    for row in table() {
        let datatype = row.datatype;
        assert_eq!(datatype.is_special(), special.contains(&datatype), "{datatype}");
        assert_eq!(datatype.is_primitive(), row.base_type() == Some("anyAtomicType"), "{datatype}");
        assert!(!(datatype.is_special() && datatype.is_primitive()), "{datatype}");
    }
}

#[test]
fn ds_7_the_variety_is_that_of_the_table() {
    for row in table() {
        let expected = row.property(3).map(|variety| match variety {
            "atomic" => Variety::Atomic,
            "list" => Variety::List,
            other => panic!("{other} is no variety of a built-in datatype"),
        });
        assert_eq!(row.datatype.variety(), expected, "{}", row.name());
        assert_eq!(SimpleType::from(row.datatype).variety(), expected, "{}", row.name());
    }
}

#[test]
fn ds_8_the_primitive_datatype_is_that_of_the_table() {
    for row in table() {
        assert_eq!(row.datatype.primitive().map(Primitive::name), row.property(4), "{}", row.name());
        assert_eq!(SimpleType::from(row.datatype).primitive(), row.datatype.primitive());
    }
}

#[test]
fn ds_9_three_datatypes_are_lists() {
    for row in table() {
        assert_eq!(row.datatype.item_type().map(Datatype::name), row.item_type(), "{}", row.name());
    }
    let names = Datatype::all().into_iter().filter_map(Datatype::item_type).map(Datatype::name);
    assert!(names.eq(["NMTOKEN", "IDREF", "ENTITY"]));
}

#[test]
fn ds_16_a_facet_has_an_iri_that_is_no_datatype() {
    let names = [
        "length",
        "minLength",
        "maxLength",
        "pattern",
        "enumeration",
        "whiteSpace",
        "maxInclusive",
        "maxExclusive",
        "minExclusive",
        "minInclusive",
        "totalDigits",
        "fractionDigits",
        "assertions",
        "explicitTimezone",
    ];
    assert_eq!(FacetKind::all().map(FacetKind::name), names);
    for facet in FacetKind::all() {
        assert_eq!(facet.iri(), format!("http://www.w3.org/2001/XMLSchema#{}", facet.name()).as_str());
        assert_eq!(facet.to_string(), facet.name());
        assert_eq!(Datatype::from_iri(facet.iri()), None);
    }
}

#[test]
fn ds_18_each_primitive_datatype_is_a_datatype_of_the_same_name() {
    let primitives = Primitive::all().map(Datatype::from);
    let expected = Datatype::all().into_iter().filter(|datatype| datatype.is_primitive()).collect::<Vec<_>>();
    assert_eq!(primitives.to_vec(), expected);
    for primitive in Primitive::all() {
        assert_eq!(Datatype::from(primitive).name(), primitive.name());
        assert_eq!(Datatype::from(primitive).primitive(), Some(primitive));
        assert_eq!(primitive.to_string(), format!("xs:{}", primitive.name()));
    }
}

#[test]
fn ff_1_the_fundamental_facets_are_those_of_the_table() {
    for row in table() {
        let datatype = row.datatype;
        let ordered = datatype.ordered().map(|ordered| match ordered {
            Ordered::False => "false",
            Ordered::Partial => "partial",
            Ordered::Total => "total",
        });
        let cardinality = datatype.cardinality().map(|cardinality| match cardinality {
            Cardinality::Finite => "finite",
            Cardinality::CountablyInfinite => "countably infinite",
        });
        let of = |value: Option<bool>| value.map(|value| value.to_string());
        assert_eq!(ordered, row.property(6), "{datatype}");
        assert_eq!(of(datatype.bounded()).as_deref(), row.property(7), "{datatype}");
        assert_eq!(cardinality, row.property(8), "{datatype}");
        assert_eq!(of(datatype.numeric()).as_deref(), row.property(9), "{datatype}");

        let handle = SimpleType::from(datatype);
        assert_eq!(handle.ordered(), datatype.ordered());
        assert_eq!(handle.bounded(), datatype.bounded());
        assert_eq!(handle.cardinality(), datatype.cardinality());
        assert_eq!(handle.numeric(), datatype.numeric());
    }
}

#[test]
fn ff_2_a_restriction_keeps_the_order_of_its_base_type() {
    for datatype in Datatype::all().into_iter().filter(|datatype| !datatype.is_primitive()) {
        if let Some(primitive) = datatype.primitive() {
            assert_eq!(datatype.ordered(), Datatype::from(primitive).ordered(), "{datatype}");
        }
    }
    assert_eq!(Datatype::DateTimeStamp.ordered(), Some(Ordered::Partial));
}

#[test]
fn ff_4_only_the_datatypes_with_two_bounds_and_boolean_are_finite() {
    let names = |is_member: fn(Datatype) -> bool| {
        let members = Datatype::all().into_iter().filter(|datatype| is_member(*datatype));
        members.map(Datatype::name).collect::<Vec<_>>().join(" ")
    };
    let bounded = "float double long int short byte unsignedLong unsignedInt unsignedShort unsignedByte";
    assert_eq!(names(|datatype| datatype.bounded() == Some(true)), bounded);
    assert_eq!(
        names(|datatype| datatype.cardinality() == Some(Cardinality::Finite)),
        format!("boolean {bounded}")
    );
}

#[test]
fn ws_3_white_space_is_that_of_the_table() {
    for row in table() {
        let expected = row.property(5).map(|white_space| match white_space {
            "preserve" => WhiteSpace::Preserve,
            "replace" => WhiteSpace::Replace,
            "collapse" => WhiteSpace::Collapse,
            other => panic!("{other} is no value of whiteSpace"),
        });
        let datatype = row.datatype;
        assert_eq!(datatype.facets().white_space(), expected, "{datatype}");
        assert_eq!(SimpleType::from(datatype).facets().white_space(), expected, "{datatype}");
        let is_fixed = !datatype.is_special() && datatype.primitive() != Some(Primitive::String);
        assert_eq!(datatype.facets().is_fixed(FacetKind::WhiteSpace), is_fixed, "{datatype}");
    }
}

/// The names are looked up by a number that is made from their length, and the sum has to fit 32 bits.
#[cfg(target_pointer_width = "32")]
#[test]
fn a_text_of_any_length_can_be_looked_up_as_a_name() {
    for length in [204_522_252, 204_522_253, 400_000_000] {
        assert_eq!(Datatype::from_name(&"a".repeat(length)), None, "{length}");
    }
}

#[test]
fn ds_19_a_facet_is_found_by_its_name_and_by_its_iri() {
    for facet in FacetKind::all() {
        assert_eq!(FacetKind::from_name(facet.name()), Some(facet));
        assert_eq!(FacetKind::from_iri(facet.iri()), Some(facet));
        assert_eq!(FacetKind::from_iri(facet.iri().as_str()), Some(facet));
        assert_eq!(FacetKind::from_name(facet.iri().as_str()), None);
        assert_eq!(FacetKind::from_iri(facet.name()), None);
    }
    for name in ["", "minlength", "MinLength", "xs:minLength", "minLength ", "string"] {
        assert_eq!(FacetKind::from_name(name), None, "{name:?}");
    }
    for datatype in Datatype::all() {
        assert_eq!(FacetKind::from_iri(datatype.iri()), None, "{datatype}");
        for usage in FacetKind::all().into_iter().filter_map(|facet| datatype.facet_usage_iri(facet)) {
            assert_eq!(FacetKind::from_iri(usage), None, "{datatype}");
        }
    }
}

#[test]
fn ds_19_the_values_of_two_facets_have_the_names_of_the_recommendation() {
    for (value, name) in [
        (WhiteSpace::Preserve, "preserve"),
        (WhiteSpace::Replace, "replace"),
        (WhiteSpace::Collapse, "collapse"),
    ] {
        assert_eq!((value.name(), WhiteSpace::from_name(name)), (name, Some(value)));
    }
    for (value, name) in [
        (ExplicitTimezone::Required, "required"),
        (ExplicitTimezone::Prohibited, "prohibited"),
        (ExplicitTimezone::Optional, "optional"),
    ] {
        assert_eq!((value.name(), ExplicitTimezone::from_name(name)), (name, Some(value)));
    }
    for name in ["", "Collapse", " collapse", "Required", "none"] {
        assert_eq!((WhiteSpace::from_name(name), ExplicitTimezone::from_name(name)), (None, None), "{name:?}");
    }
}
