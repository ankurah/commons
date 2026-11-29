//! A model's mint: the creation events of its definitions, kept as text in the `.akev` file
//! beside its struct. An entity's id is the hash of its creation event, so a mint gives the
//! model and each of its properties the same id on every node that imports it, and the
//! struct declares those ids. `seed` imports the mints of the models an application uses.
//!
//! Nothing lists the models. Each struct is given its mint where it is declared, by
//! `minted!`, which also tests that the mint states exactly what the struct declares. A
//! struct that is new, or whose declaration changed, fails that test, and the failure gives
//! the mint and the ids it needs.
//!
//! What a mint cannot do yet:
//!
//! - Its ids hold for one format. They stay valid only while Ankurah's event format, the way
//!   its last-writer-wins backend encodes values, and what registering a declaration writes
//!   stay as they are.
//! - A reference property does not say what it refers to: registration writes a reference's
//!   target model empty (Ankurah issue 513), and the mint states what registration writes.
//! - Only a definition's creation is kept. A declaration that changes is given new
//!   definitions, with new ids, rather than a change to the old ones.
//!
//! Nothing is signed: what vouches for a mint is the repository it is committed to.

use ankurah::Model;

// A build that enables no namespace has no model to check, or to give a mint.
#[cfg(test)]
#[cfg_attr(not(feature = "identity"), allow(dead_code))]
pub(crate) mod check;

/// The text of one model's mint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mint {
    /// The name of the file beside the model's struct that holds the text, which an error
    /// names.
    pub file: &'static str,
    pub text: &'static str,
}

/// A model whose definitions are minted: its struct declares their ids, and its mint is kept
/// beside it.
pub trait Minted: Model {
    const MINT: Mint;
}

/// Gives `$model` the mint in `$file`, the `.akev` file beside the struct's source, and tests
/// that the mint states what the struct declares (`check::assert_minted`). `$records`, where
/// given, are the records minted with the model, after its definitions.
#[allow(unused_macros)]
macro_rules! minted {
    ($model:ident, $file:literal) => {
        $crate::minted::minted!($model, $file, &[]);
    };
    ($model:ident, $file:literal, $records:expr) => {
        impl $crate::minted::Minted for $model {
            const MINT: $crate::minted::Mint = $crate::minted::Mint { file: $file, text: include_str!($file) };
        }

        #[cfg(test)]
        mod mint {
            #[test]
            fn states_what_the_struct_declares() {
                $crate::minted::check::assert_minted::<super::$model>(file!(), $records);
            }
        }
    };
}

#[allow(unused_imports)]
pub(crate) use minted;
