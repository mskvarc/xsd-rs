//! A place for a text between two pages that nobody can read, so that a read outside the text is a crash.

#[cfg(all(unix, not(miri)))]
mod pages {
    use core::{ptr, slice};

    /// The bytes of the readable part and of each guard, which is a multiple of the size of a page on every system.
    const SIZE: usize = 1 << 16;

    /// A readable part of memory with a guard before and after it.
    pub(in crate::kernel::tests) struct GuardedText {
        /// The start of the readable part.
        start: *mut u8,
    }

    impl GuardedText {
        /// Asks the system for the memory.
        #[expect(unsafe_code, reason = "a part of memory that cannot be read comes from the system")]
        pub(in crate::kernel::tests) fn new() -> GuardedText {
            let flags = libc::MAP_PRIVATE | libc::MAP_ANON;
            // SAFETY: a new mapping at a place that the system chooses touches no other memory.
            let guard = unsafe { libc::mmap(ptr::null_mut(), 3 * SIZE, libc::PROT_NONE, flags, -1, 0) };
            assert_ne!(guard, libc::MAP_FAILED, "the system gives no memory");
            // SAFETY: the mapping has three parts of this size.
            let start = unsafe { guard.byte_add(SIZE) };
            // SAFETY: the part belongs to the new mapping, and nobody uses it.
            let changed = unsafe { libc::mprotect(start, SIZE, libc::PROT_READ | libc::PROT_WRITE) };
            assert_eq!(changed, 0, "the system does not open the part in the middle");
            GuardedText { start: start.cast() }
        }

        /// The text with a guard right behind it.
        pub(in crate::kernel::tests) fn before_a_guard(&mut self, text: &[u8]) -> &[u8] {
            let place = &mut self.readable()[SIZE - text.len()..];
            place.copy_from_slice(text);
            place
        }

        /// The text with a guard right before it.
        pub(in crate::kernel::tests) fn behind_a_guard(&mut self, text: &[u8]) -> &[u8] {
            let place = &mut self.readable()[..text.len()];
            place.copy_from_slice(text);
            place
        }

        /// The readable part.
        #[expect(unsafe_code, reason = "a part of memory from the system")]
        fn readable(&mut self) -> &mut [u8] {
            // SAFETY: the readable part has this size, belongs to this value alone, and the system filled it with zeros.
            unsafe { slice::from_raw_parts_mut(self.start, SIZE) }
        }
    }

    impl Drop for GuardedText {
        #[expect(unsafe_code, reason = "the memory goes back to the system")]
        fn drop(&mut self) {
            // SAFETY: the mapping starts one guard before this part.
            let guard = unsafe { self.start.byte_sub(SIZE) };
            // SAFETY: the mapping has this size, belongs to this value alone, and no text in it is borrowed any more.
            unsafe { libc::munmap(guard.cast(), 3 * SIZE) };
        }
    }
}

#[cfg(not(all(unix, not(miri))))]
mod pages {
    use alloc::boxed::Box;

    /// An allocation of the size of the text. Miri finds a read outside it, and another system may not.
    pub(in crate::kernel::tests) struct GuardedText(Box<[u8]>);

    impl GuardedText {
        /// An empty text.
        pub(in crate::kernel::tests) fn new() -> GuardedText {
            GuardedText(Box::default())
        }

        /// The text in an allocation of its own.
        pub(in crate::kernel::tests) fn before_a_guard(&mut self, text: &[u8]) -> &[u8] {
            self.0 = text.into();
            &self.0
        }

        /// The same, because the allocation starts where the text does.
        pub(in crate::kernel::tests) fn behind_a_guard(&mut self, text: &[u8]) -> &[u8] {
            self.before_a_guard(text)
        }
    }
}

pub(super) use crate::kernel::tests::guarded_text::pages::GuardedText;
