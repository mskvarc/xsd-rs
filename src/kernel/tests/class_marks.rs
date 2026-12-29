use crate::kernel::{
    byte_class::{ByteClass, has},
    class_marks::{MOST, class_marks},
    portable,
    tests::{
        classes::{Ascii, Everything, Most, Single},
        inputs::Inputs,
    },
};

/// Compares the kernel for one class.
fn compare<C: ByteClass>() {
    Inputs::of_bytes(has::<C>).compare(
        |text| (text.len() <= MOST).then(|| portable::class_marks::class_marks::<C>(text)),
        class_marks::<C>,
    );
}

#[test]
fn the_marks_of_a_class_are_the_portable_ones() {
    compare::<Ascii>();
    compare::<Single>();
    compare::<Everything>();
    compare::<Most>();
}

#[test]
fn a_mark_stands_for_each_byte_outside_the_class_and_behind_the_text() {
    assert_eq!(class_marks::<Ascii>(b""), Some(u32::MAX));
    assert_eq!(class_marks::<Ascii>(b"a b"), Some(!0b101));
    assert_eq!(class_marks::<Ascii>(&[b'a'; 31]), Some(1 << 31));
    assert_eq!(class_marks::<Ascii>(&[b'a'; 32]), Some(0));
    assert_eq!(class_marks::<Ascii>(&[b'a'; 33]), None);
}
