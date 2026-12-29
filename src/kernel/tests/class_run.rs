use crate::kernel::{
    byte_class::{ByteClass, has},
    class_run::{class_run, is_run},
    portable,
    tests::{
        classes::{Ascii, Everything, Items, Letters, ManyHalves, Most, MostInPairs, Single},
        inputs::Inputs,
    },
};

/// Compares the kernel for one class. The texts are of its bytes, and then of its pairs and a few of its bytes.
fn compare<C: ByteClass>() {
    let portable = |text: &[u8]| {
        let is_run = [portable::class_run::is_short_run::<C>, portable::class_run::is_long_run::<C>];
        (portable::class_run::class_run::<C>(text), is_run[usize::from(text.len() > 16)](text))
    };
    let kernel = |text: &[u8]| (class_run::<C>(text), is_run::<C>(text));
    Inputs::of_bytes(has::<C>).compare(portable, kernel);
    if !C::PAIRS.is_empty() {
        let pairs = C::PAIRS.iter().flat_map(|(first, (from, to))| [[*first, *from], [*first, *to]]);
        let others = [*b"a-", *b"-a", [0x80, 0xE3], [0xC3, 0xC3], *b" -"];
        Inputs::of_bytes(has::<C>).with_others(pairs.chain(others)).compare(portable, kernel);
    }
}

#[test]
fn a_run_of_a_class_ends_where_the_portable_one_ends() {
    compare::<Ascii>();
    compare::<Letters>();
    compare::<Single>();
    compare::<Everything>();
    compare::<Most>();
}

#[test]
fn a_run_of_a_class_with_pairs_ends_where_the_portable_one_ends() {
    compare::<MostInPairs>();
    compare::<ManyHalves>();
    compare::<Items>();
}

#[test]
fn a_run_ends_at_the_first_byte_outside_the_class() {
    for (text, end) in [("", 0), ("a", 1), (" a", 0), ("a:b-c_d.9 e", 9), ("é", 0), ("a\0", 1)] {
        assert_eq!(class_run::<Ascii>(text.as_bytes()), end, "{text:?}");
    }
}

#[test]
fn a_run_ends_inside_a_pair() {
    for (text, end) in [
        ("  ", 1),
        ("a b  c", 4),
        ("ab", 1),
        ("ba", 2),
        ("cccccccccccccccc  ", 17),
        ("ccccccccccccccc  c", 16),
    ] {
        assert_eq!(class_run::<MostInPairs>(text.as_bytes()), end, "{text:?}");
    }
}
