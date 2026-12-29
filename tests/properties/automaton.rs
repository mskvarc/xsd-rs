//! A second opinion on a lexical space, from the regular expression that the Recommendation gives for it.

use regex_automata::{
    Anchored,
    Input,
    MatchKind,
    hybrid::dfa::{Cache, DFA},
    nfa::thompson,
    util::syntax,
};
use std::cell::RefCell;

/// An automaton that says where a text stops being the start of a literal.
///
/// The expression is followed by a byte that no text holds. A state is then dead as soon as no continuation reaches a
/// match, and a text is a literal when that byte leads to one.
pub(crate) struct Automaton {
    /// The states, which are made when a text first reaches them.
    states: DFA,
    /// The states that exist.
    cache: RefCell<Cache>,
}

/// The byte that ends every text. UTF-8 never uses it.
const END: u8 = 0xFF;

impl Automaton {
    /// The automaton of an expression that a whole literal matches.
    pub(crate) fn new(expression: &str) -> Automaton {
        let states = DFA::builder()
            .syntax(syntax::Config::new().utf8(false))
            .thompson(thompson::Config::new().utf8(false))
            .configure(DFA::config().match_kind(MatchKind::All).cache_capacity(64 << 20))
            .build(&format!(r"(?:{expression})(?-u:\x{END:X})"))
            .unwrap();
        let cache = RefCell::new(states.create_cache());
        Automaton { states, cache }
    }

    /// The byte offset of the first character that no literal goes on with, or the length of a text that ends too
    /// early. `None` for a literal.
    pub(crate) fn fault(&self, text: &str) -> Option<usize> {
        let cache = &mut *self.cache.borrow_mut();
        let start = Input::new(text).anchored(Anchored::Yes);
        let mut state = self.states.start_state_forward(cache, &start).unwrap();
        for (position, byte) in text.bytes().chain([END]).enumerate() {
            state = self.states.next_state(cache, state, byte).unwrap();
            if state.is_dead() {
                return Some(text.floor_char_boundary(position));
            }
        }
        assert!(
            self.states.next_eoi_state(cache, state).unwrap().is_match(),
            "{text:?} is no literal and has no fault"
        );
        None
    }
}

#[test]
fn an_automaton_finds_the_place_that_no_literal_goes_beyond() {
    let automaton = Automaton::new("a(bc)?|é[0-9]{2}");
    let cases = [
        ("a", None),
        ("abc", None),
        ("é12", None),
        ("", Some(0)),
        ("ab", Some(2)),
        ("abd", Some(2)),
        ("ad", Some(1)),
        ("abca", Some(3)),
        ("é1", Some(3)),
        ("éé", Some(2)),
        ("ê", Some(0)),
    ];
    for (text, fault) in cases {
        assert_eq!(automaton.fault(text), fault, "{text:?}");
    }
}
