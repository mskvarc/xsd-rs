//! All vectors together, merged by datatype and literal.

use crate::{
    definition::Definition,
    importer,
    rulings::Rulings,
    vector::{Relation, Subject, TypedLiteral, Vector},
};
use std::{collections::BTreeMap, fs, path::Path};

/// The answers that tests give to one question, each with the tests that give it.
pub(crate) type Answers<A> = BTreeMap<A, Vec<String>>;

/// The vectors of any number of sources.
#[derive(Debug, Default)]
pub(crate) struct Collection {
    /// What the tests say about each literal, or about the definition where there is no literal.
    pub(crate) entries: BTreeMap<(Subject, Option<String>), Entry>,
}

/// What the tests say about one literal.
#[derive(Debug, Default)]
pub(crate) struct Entry {
    /// Whether it is valid.
    pub(crate) validity: Answers<bool>,
    /// Its canonical representation.
    pub(crate) canonical: Answers<String>,
    /// How its value relates to others.
    pub(crate) relations: Answers<(Relation, TypedLiteral)>,
}

impl Entry {
    /// The names of all tests about the literal.
    pub(crate) fn tests(&self) -> impl Iterator<Item = &String> {
        self.validity.values().flatten()
    }
}

impl Collection {
    /// Every vector there is. That is the stored ones, and with `XSD_CORPUS` set those that are made from it.
    pub(crate) fn load() -> Result<Self, String> {
        let mut collection = Self::stored()?;
        if let Some(directory) = importer::imported()? {
            for source in importer::sources()?.iter().filter(|source| !source.is_stored) {
                collection.read(&directory.join(format!("vectors/{}.jsonl", source.name)))?;
            }
        }
        Ok(collection)
    }

    /// The vectors that are in the repository.
    pub(crate) fn stored() -> Result<Self, String> {
        let mut collection = Self::default();
        for source in importer::sources()?.iter().filter(|source| source.is_stored) {
            collection.read(&importer::directory().join(format!("vectors/{}.jsonl", source.name)))?;
        }
        Ok(collection)
    }

    /// Adds the vectors of a file.
    fn read(&mut self, path: &Path) -> Result<(), String> {
        let text = fs::read_to_string(path).map_err(|fault| format!("{}: {fault}", path.display()))?;
        text.lines().try_for_each(|line| {
            self.add(Vector::from_line(line)?);
            Ok(())
        })
    }

    /// Adds one vector to what is known about its literal.
    pub(crate) fn add(&mut self, vector: Vector) {
        let entry = self.entries.entry((vector.subject, vector.literal)).or_default();
        for (relation, other) in vector.relations {
            entry.relations.entry((relation, other)).or_default().extend_from_slice(&vector.tests);
        }
        if let Some(canonical) = vector.canonical {
            entry.canonical.entry(canonical).or_default().extend_from_slice(&vector.tests);
        }
        entry.validity.entry(vector.is_valid).or_default().extend(vector.tests);
    }

    /// The literals of one built-in datatype, those with declarations around them included.
    pub(crate) fn literals_of(&self, datatype: &str) -> impl Iterator<Item = (&Subject, &str, &Entry)> {
        let wanted = Definition::BuiltIn(datatype.to_owned());
        self.entries
            .iter()
            .filter(move |((subject, _), _)| subject.datatype == wanted)
            .filter_map(|((subject, literal), entry)| Some((subject, literal.as_deref()?, entry)))
    }

    /// One sentence for each question that two tests answer in different ways and no ruling settles.
    pub(crate) fn disagreements(&self, rulings: &Rulings) -> Vec<String> {
        let mut found = Vec::new();
        for ((subject, literal), entry) in &self.entries {
            let place = literal
                .as_ref()
                .map_or_else(|| subject.to_string(), |literal| format!("{literal:?} of {subject}"));
            if entry.validity.len() > 1 && rulings.validity(subject, literal.as_deref()).is_none() {
                found.push(format!("{place}: valid by {:?}", entry.validity));
            }
            if entry.canonical.len() > 1 && rulings.canonical(subject, literal.as_deref()).is_none() {
                found.push(format!("{place}: canonical by {:?}", entry.canonical));
            }
            let (Definition::BuiltIn(datatype), Some(text)) = (&subject.datatype, literal) else {
                continue;
            };
            let this = TypedLiteral {
                datatype: datatype.clone(),
                text: text.clone(),
            };
            let relations = self.relations_of(subject, &this);
            for (at, (relation, other, tests)) in relations.iter().enumerate() {
                let against = relations
                    .iter()
                    .skip(at + 1)
                    .filter(|(second, literal, _)| literal == other && relation.excludes(*second));
                for (second, _, second_tests) in against {
                    if rulings.relation(&this, other).is_none() {
                        found.push(format!(
                            "{this} is {} to {other} by {tests:?} and {} by {second_tests:?}",
                            relation.name(),
                            second.name()
                        ));
                    }
                }
            }
        }
        found
    }

    /// The relations that a literal takes part in on either side, seen from its own side.
    fn relations_of<'a>(&'a self, subject: &Subject, this: &TypedLiteral) -> Vec<(Relation, &'a TypedLiteral, &'a [String])> {
        let Some((key, entry)) = self.entries.get_key_value(&(subject.clone(), Some(this.text.clone()))) else {
            return Vec::new();
        };
        let own = entry.relations.iter().map(|((relation, other), tests)| (*relation, other, tests.as_slice()));
        let mut all: Vec<_> = own.collect();
        let others: Vec<_> = all.iter().map(|(_, other, _)| *other).collect();
        for other in others {
            let subject = Subject {
                datatype: Definition::BuiltIn(other.datatype.clone()),
                context: key.0.context.clone(),
            };
            let back = self.entries.get(&(subject, Some(other.text.clone())));
            for ((relation, target), tests) in back.into_iter().flat_map(|entry| &entry.relations) {
                if target == this && other != this {
                    all.push((relation.reversed(), other, tests.as_slice()));
                }
            }
        }
        all
    }
}
