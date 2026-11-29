use super::*;
use ankurah::Model;
use std::{fs, path::PathBuf};

/// A struct with no mint and no ids yet, as a new component starts.
#[derive(Model, Debug, Clone)]
#[model(label = "example.fresh")]
#[model(no_ffi)]
pub struct Fresh {
    #[active_type(LWW)]
    pub title: String,
    #[active_type(LWW)]
    pub weight: Option<i64>,
}

fn stale(descriptor: &'static ModelStructDescriptor, text: &'static str, records: &[Record]) -> Stale {
    examine(descriptor, Mint { file: "example.akev", text }, records).unwrap_err()
}

/// Leaks `text`, which a `Mint` holds for the life of the program.
fn kept(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

// What a person does with a new struct: take the mint the failure gives, then the ids.
#[test]
fn a_struct_with_no_mint_is_given_one_that_then_lacks_only_its_ids() {
    let empty = stale(Fresh::descriptor(), "", &[]);
    assert!(empty.restated);
    let needed =
        ["the model's definition", "the definition of the property `title`", "the link that gives the model the property `weight`"];
    for needed in needed {
        assert!(
            empty.problems.iter().any(|problem| problem == &format!("it states no event of {needed} as the struct declares it")),
            "{needed}"
        );
    }

    let given = stale(Fresh::descriptor(), kept(empty.text.clone()), &[]);
    assert!(!given.restated, "the mint it gave states every event: {:?}", given.problems);
    assert_eq!(given.text, empty.text, "and stating it again draws nothing anew");
    assert_eq!(given.ids, empty.ids);
    assert_eq!(given.problems.len(), 3, "the model's id and each property's: {:?}", given.problems);
    assert!(given.problems[0].ends_with("and the struct declares none"), "{}", given.problems[0]);
    assert!(given.ids[0].starts_with("#[model(id = \""));
    assert!(given.ids[2].ends_with("on `weight`"));
}

// A declaration that changes keeps the events it still needs, and so their ids.
#[test]
fn a_changed_struct_keeps_the_events_it_still_needs() {
    /// `Fresh`, with its first property gone.
    mod changed {
        use ankurah::Model;

        #[derive(Model, Debug, Clone)]
        #[model(label = "example.fresh")]
        #[model(no_ffi)]
        pub struct Fresh {
            #[active_type(LWW)]
            pub weight: Option<i64>,
        }
    }
    let before = stale(Fresh::descriptor(), "", &[]);
    let after = stale(changed::Fresh::descriptor(), kept(before.text.clone()), &[]);
    assert!(after.restated);
    assert_eq!(after.ids[0], before.ids[0], "the model keeps its id");
    assert_eq!(after.ids[1].split(' ').next(), before.ids[2].split(' ').next(), "and so does the property that stays");
    let unneeded: Vec<_> = after.problems.iter().filter(|problem| problem.ends_with("which the struct does not need")).collect();
    assert_eq!(unneeded.len(), 2, "the definition of `title` and its link: {:?}", after.problems);
}

#[test]
fn a_mint_that_does_not_read_is_said_to_and_stated_anew() {
    let unread = stale(Fresh::descriptor(), "[not an id]", &[]);
    assert!(unread.problems[0].starts_with("it does not read: "), "{}", unread.problems[0]);
    assert!(unread.restated);
}

// The ids a struct declares are compared with the mint, whichever way they differ.
#[cfg(feature = "records")]
#[test]
fn a_struct_that_declares_other_ids_than_its_mint_states_fails_naming_each() {
    /// `records::Expiry`, declaring ids that are not its mint's.
    mod other {
        use crate::ankurah_patch::Timestamp;
        use ankurah::Model;

        #[derive(Model, Debug, Clone)]
        #[model(label = "org.ankurah.commons.records.expiry")]
        #[model(id = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAE")]
        #[model(no_ffi)]
        pub struct Expiry {
            #[active_type(LWW)]
            #[property(id = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAI")]
            pub expires: Timestamp,
        }
    }
    use crate::records::Expiry;
    assert!(examine(Expiry::descriptor(), Expiry::MINT, &[]).is_ok());
    let stale = examine(other::Expiry::descriptor(), Expiry::MINT, &[]).unwrap_err();
    assert!(!stale.restated, "the events are the ones the struct needs");
    let declared = Expiry::descriptor();
    assert_eq!(
        stale.problems,
        [
            format!(
                "it states the model's id as {}, and the struct declares AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAE",
                declared.explicit_id.unwrap()
            ),
            format!(
                "it states the id of the property `expires` as {}, and the field declares AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAI",
                declared.properties[0].explicit_id.unwrap()
            ),
        ]
    );
}

// The records minted with a model are part of what its mint must state.
#[test]
fn a_record_the_mint_lacks_is_named_and_one_it_no_longer_needs_too() {
    let record = |name: &'static str| Record { name, values: vec![("title", name.to_owned().into())] };
    let both = stale(Fresh::descriptor(), "", &[record("first"), record("second")]);
    let text = kept(both.text.clone());

    let one_more = stale(Fresh::descriptor(), text, &[record("first"), record("second"), record("third")]);
    assert!(
        one_more.problems.contains(&"it states no event of the record `third` as the struct declares it".to_owned()),
        "{:?}",
        one_more.problems
    );

    let one_fewer = stale(Fresh::descriptor(), text, &[record("first")]);
    assert!(one_fewer.restated);
    assert_eq!(one_fewer.problems.iter().filter(|problem| problem.ends_with("which the struct does not need")).count(), 1);
}

/// The sources of the components.
fn components() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/component")
}

/// What is wrong under `directory` with how structs are given their mints: a struct that
/// derives `Model` in a file with no `minted!` naming the `.akev` file beside it, and an
/// `.akev` file that no struct beside it names.
fn unminted(directory: &Path) -> Vec<String> {
    let mut wrong = Vec::new();
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            wrong.extend(unminted(&path));
            continue;
        }
        let beside = |extension: &str| path.with_extension(extension);
        let mint = format!("\"{}\"", beside("akev").file_name().unwrap().to_string_lossy());
        let names_its_mint = |source: String| source.contains("minted!(") && source.contains(&mint);
        match path.extension().and_then(|extension| extension.to_str()) {
            Some("rs") => {
                let source = fs::read_to_string(&path).unwrap();
                if derives_model(&source) && !names_its_mint(source) {
                    wrong.push(format!("{} derives Model and is given no mint", path.display()));
                }
            }
            Some("akev") if !fs::read_to_string(beside("rs")).is_ok_and(names_its_mint) => {
                wrong.push(format!("{} is the mint of no struct beside it", path.display()));
            }
            _ => {}
        }
    }
    wrong.sort();
    wrong
}

/// Whether `source` derives `Model` for a struct, wherever in a derive's list it stands.
fn derives_model(source: &str) -> bool {
    let derives = source.split("#[derive(").skip(1).filter_map(|rest| rest.split_once(')')).map(|(derived, _)| derived);
    derives.flat_map(|derived| derived.split(',')).any(|path| path.trim().rsplit("::").next() == Some("Model"))
}

// Nothing lists the models, so this is what keeps a new struct from going without a mint.
#[test]
fn every_component_is_given_its_mint_and_every_mint_is_a_components() {
    assert_eq!(unminted(&components()), Vec::<String>::new());
}

#[test]
fn a_struct_without_a_mint_and_a_mint_without_a_struct_are_named() {
    let src = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| fs::write(src.path().join(name), text).unwrap();
    write("minted.rs", "#[derive(Model)]\npub struct Minted {}\ncrate::minted::minted!(Minted, \"minted.akev\");\n");
    write("minted.akev", "");
    write("bare.rs", "#[derive(Debug, ankurah::Model)]\npub struct Bare {}\n");
    write("other.rs", "#[derive(Debug, Modelled)]\npub struct Other {}\n");
    write("stray.akev", "");
    write("mod.rs", "mod bare;\nmod minted;\n");
    let named: Vec<String> = unminted(src.path()).into_iter().map(|wrong| wrong.rsplit('/').next().unwrap().to_owned()).collect();
    assert_eq!(named, ["bare.rs derives Model and is given no mint", "stray.akev is the mint of no struct beside it"]);
}
