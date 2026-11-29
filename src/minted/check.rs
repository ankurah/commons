//! Whether a model's mint states what its struct declares, and the mint the struct needs when
//! it does not. The test that `minted!` gives each struct runs it.
//!
//! To mint a struct that is new or has changed, run its test with `ANKURAH_COMMONS_MINT`
//! set, which writes the mint into the struct's `.akev` file (an empty file, for a new
//! struct), then give the struct the ids the failure prints:
//!
//! ```sh
//! ANKURAH_COMMONS_MINT=1 cargo test --all-features principal::mint
//! ```
//!
//! An event whose operations are unchanged keeps its nonce and timestamp, and so its id: only
//! what the declaration changed is drawn anew.

use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use ankurah::{
    core::{
        property::backend::{LWWBackend, PropertyBackend},
        schema::ModelStructDescriptor,
    },
    proto::{Event, ModelId, OperationSet},
    value::Value,
    EntityId, PropertyId,
};

use super::{Mint, Minted};
use crate::{
    akev::{self, BackendOperations, Genesis, Operations},
    registration::{self, Definition},
};

#[cfg(test)]
mod tests;

/// The environment variable that makes a failing check write the mint the struct needs.
const WRITE: &str = "ANKURAH_COMMONS_MINT";

/// A record minted with a model, after its definitions, as each kind of edge is with
/// `graph::EdgeKind`.
pub(crate) struct Record {
    /// What a failure calls it.
    pub name: &'static str,
    /// Its values, each under the name of one of the model's properties.
    pub values: Vec<(&'static str, Value)>,
}

/// Fails unless `M`'s mint states exactly the definitions its struct declares, then
/// `records`, and the struct declares the ids the mint states. The failure says what differs,
/// and gives the mint and the ids the struct needs. `source` is the struct's source, as
/// `file!()` names it: with `ANKURAH_COMMONS_MINT` set, the mint is written into the file
/// beside it.
pub(crate) fn assert_minted<M: Minted>(source: &str, records: &[Record]) {
    let Err(stale) = examine(M::descriptor(), M::MINT, records) else { return };
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(source).with_file_name(M::MINT.file);
    let write = stale.restated && std::env::var_os(WRITE).is_some();
    if write {
        fs::write(&path, &stale.text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    }
    panic!("{}", stale.report(&path, write));
}

/// What is wrong with a mint, and what it and its struct should say.
#[derive(Debug)]
struct Stale {
    struct_name: &'static str,
    /// Each thing that differs, as a clause about the mint.
    problems: Vec<String>,
    /// Whether the mint's events differ from what the struct needs, so that the file needs
    /// `text` in its place.
    restated: bool,
    /// The mint the struct needs, keeping every event of the old one that still serves.
    text: String,
    /// The attributes that declare the ids `text` states.
    ids: Vec<String>,
}

impl Stale {
    fn report(&self, path: &Path, wrote: bool) -> String {
        let mut report = format!("{} does not state what `{}` declares:", path.display(), self.struct_name);
        for problem in &self.problems {
            report.push_str("\n  - ");
            report.push_str(problem);
        }
        if wrote {
            report.push_str("\n\nWrote the mint the struct needs into that file.");
        } else if self.restated {
            report.push_str(&format!("\n\nThe file should hold this, which {WRITE}=1 writes:\n\n{}", self.text));
        }
        report.push_str("\n\nThe struct declares its ids so:\n");
        for id in &self.ids {
            report.push_str("\n    ");
            report.push_str(id);
        }
        report
    }
}

/// Compares `mint` with what `descriptor` declares, and `records` after it.
fn examine(descriptor: &'static ModelStructDescriptor, mint: Mint, records: &[Record]) -> Result<(), Stale> {
    let mut problems = Vec::new();
    let kept = match akev::read(&[(Path::new(mint.file), mint.text)]) {
        Ok(mut files) => files.remove(0),
        Err(error) => {
            problems.push(format!("it does not read: {error}"));
            Vec::new()
        }
    };
    let mut keeping = Keeping::new(&kept);
    let mut geneses = registration::definitions(descriptor, |definition, operations| keeping.creation(named(definition), operations))
        .expect("a declaration's definitions build");
    let id = |genesis: &Genesis| genesis.event().expect("a definition's event builds").entity_id;
    // The model's definition comes first, then each property's followed by its link's, in the
    // order the struct declares the properties.
    let model = id(&geneses[0]);
    let properties: Vec<EntityId> = geneses[1..].iter().step_by(2).map(id).collect();
    for record in records {
        let values = record.values.iter().map(|(name, value)| {
            let declared = descriptor.properties.iter().position(|property| property.name == *name);
            let declared = declared.unwrap_or_else(|| panic!("`{}` declares no property `{name}`", descriptor.name));
            (PropertyId::EntityId(properties[declared]), Some(value.clone()))
        });
        let lww = <LWWBackend as PropertyBackend>::property_backend_name().to_owned();
        let operations = Operations {
            backends: BTreeMap::from([(lww, BackendOperations::Values(values.collect()))]),
            memberships: vec![ModelId::EntityId(model)],
        };
        let built = operations.build().expect("a record's operations build");
        let (nonce, timestamp) = keeping.creation(format!("the record `{}`", record.name), &built);
        geneses.push(Genesis { nonce, timestamp, operations });
    }
    let (drawn, unneeded) = keeping.finish();
    problems.extend(drawn.into_iter().map(|needed| format!("it states no event of {needed} as the struct declares it")));
    problems.extend(unneeded.into_iter().map(|id| format!("it states the genesis of {id}, which the struct does not need")));
    let restated = !problems.is_empty();

    let mut ids = vec![format!("#[model(id = \"{model}\")]")];
    if descriptor.explicit_id != Some(model.to_base64().as_str()) {
        problems.push(format!("it states the model's id as {model}, and the struct declares {}", declared(descriptor.explicit_id)));
    }
    for (property, stated) in descriptor.properties.iter().zip(&properties) {
        ids.push(format!("#[property(id = \"{stated}\")] on `{}`", property.field));
        if property.explicit_id != Some(stated.to_base64().as_str()) {
            let field = property.field;
            problems.push(format!(
                "it states the id of the property `{field}` as {stated}, and the field declares {}",
                declared(property.explicit_id)
            ));
        }
    }
    if problems.is_empty() {
        return Ok(());
    }
    let text = akev::write(&geneses).expect("minted events are written as text");
    Err(Stale { struct_name: descriptor.name, problems, restated, text, ids })
}

/// What a failure calls one of a model's definitions.
fn named(definition: Definition) -> String {
    match definition {
        Definition::Model => "the model's definition".to_owned(),
        Definition::Property(name) => format!("the definition of the property `{name}`"),
        Definition::Link(name) => format!("the link that gives the model the property `{name}`"),
    }
}

/// An id as a struct or a field declares it, or that it declares none.
fn declared(id: Option<&str>) -> &str {
    id.unwrap_or("none")
}

/// The events a mint holds, and which of them the struct's needs have taken up.
struct Keeping<'k> {
    kept: &'k [Event],
    used: Vec<bool>,
    drawn: Vec<String>,
}

impl<'k> Keeping<'k> {
    fn new(kept: &'k [Event]) -> Self {
        Keeping { kept, used: vec![false; kept.len()], drawn: Vec::new() }
    }

    /// The nonce and timestamp of what `needed` names, whose operations are `operations`:
    /// those of the first kept event not yet used with exactly these operations, or a fresh
    /// nonce and the time now.
    fn creation(&mut self, needed: String, operations: &OperationSet) -> ([u8; 32], u64) {
        match (0..self.kept.len()).find(|&index| !self.used[index] && self.kept[index].operations() == operations) {
            Some(index) => {
                self.used[index] = true;
                (*self.kept[index].nonce(), self.kept[index].timestamp())
            }
            None => {
                self.drawn.push(needed);
                let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH).expect("the clock reads after 1970");
                (rand::random(), since_1970.as_millis().try_into().expect("milliseconds since 1970 fit in 64 bits"))
            }
        }
    }

    /// What was drawn anew, and the kept events nothing took up.
    fn finish(self) -> (Vec<String>, Vec<EntityId>) {
        let unneeded = self.kept.iter().zip(&self.used).filter(|(_, used)| !**used).map(|(event, _)| event.entity_id).collect();
        (self.drawn, unneeded)
    }
}
