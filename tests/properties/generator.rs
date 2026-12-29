//! Literals near the boundaries of a lexical space, made from fragments.

/// A xorshift generator with a fixed seed.
pub(crate) struct Random(u64);

impl Random {
    /// The generator with this seed, which is not zero.
    pub(crate) fn new(seed: u64) -> Random {
        Random(seed)
    }

    /// An index below `bound`.
    pub(crate) fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.number_below(bound.try_into().unwrap())).unwrap()
    }

    /// A number below `bound`, which can be larger than any index.
    pub(crate) fn number_below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }
}

/// Every text of up to `exhaustive` fragments, and `random` texts of up to `most` fragments.
pub(crate) fn sequences(fragments: &[&str], exhaustive: usize, random: usize, most: usize) -> Vec<String> {
    let mut texts = vec![String::new()];
    let mut layer = texts.clone();
    for _ in 0..exhaustive {
        layer = extended(&layer, fragments);
        texts.extend_from_slice(&layer);
    }
    let mut generator = Random::new(0x9e37_79b9_7f4a_7c15);
    texts.extend((0..random).map(|_| {
        let length = 1 + generator.below(most);
        (0..length).map(|_| fragments[generator.below(fragments.len())]).collect::<String>()
    }));
    texts
}

/// Every text that has one candidate of each slot, and 50,000 texts that differ in one character from one of those that
/// `is_valid` picks. The new characters are from `alphabet`.
pub(crate) fn literals(slots: &[&[&str]], alphabet: &str, is_valid: impl Fn(&str) -> bool) -> Vec<String> {
    let mut texts = slots.iter().fold(vec![String::new()], |texts, candidates| extended(&texts, candidates));
    let valid = texts.iter().filter(|text| is_valid(text)).cloned().collect::<Vec<_>>();
    assert!(!valid.is_empty(), "the slots {slots:?} make no valid literal");
    texts.extend(edits(&valid, alphabet, 50_000));
    texts
}

/// Each text with each of the endings.
fn extended(texts: &[String], endings: &[&str]) -> Vec<String> {
    texts
        .iter()
        .flat_map(|text| endings.iter().map(move |ending| format!("{text}{ending}")))
        .collect()
}

/// `count` texts that come from one of `texts` by a deletion, an insertion, a replacement or a swap of neighbours.
fn edits(texts: &[String], alphabet: &str, count: usize) -> Vec<String> {
    let alphabet = alphabet.chars().collect::<Vec<_>>();
    let mut generator = Random::new(0x2545_f491_4f6c_dd1d);
    (0..count)
        .map(|_| {
            let mut characters = texts[generator.below(texts.len())].chars().collect::<Vec<_>>();
            let place = generator.below(characters.len() + 1);
            let new = alphabet[generator.below(alphabet.len())];
            match generator.below(4) {
                0 if place < characters.len() => {
                    characters.remove(place);
                }
                1 if place + 1 < characters.len() => characters.swap(place, place + 1),
                2 if place < characters.len() => characters[place] = new,
                _ => characters.insert(place, new),
            }
            characters.into_iter().collect()
        })
        .collect()
}
