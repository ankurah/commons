//! The components a sender puts in an envelope or a row, and those a reader takes from one: one
//! component, or a tuple of them, read as a typed query reads views of one entity.

use ankurah_core_types::EntityId;

use crate::component::{EnvelopeComponent, HeldComponents, WrittenComponent};
use crate::{EncodeError, ReadError};

/// What a sender puts in an envelope or a row, or what a reader takes from one: one component, or
/// a tuple of them, each `C` or `Option<C>`. A tuple has up to twelve members, and a member may
/// itself be a tuple.
///
/// A sender gives `Option<C>` for a component it may leave out, and `None` leaves it out. A reader
/// asks for `Option<C>` for a component it can do without: `None` means the component is absent,
/// and a present `C` that is malformed is an error. Every component the tuple names is one the
/// reader understands, which is what the must-understand flags a sender sets are checked against.
pub trait ComponentTuple: sealed::Sealed {}

impl<T: sealed::Sealed> ComponentTuple for T {}

// Seals `ComponentTuple` to a component, an optional one and tuples of these, and carries what
// the envelope and its rows do with them, which nothing outside the crate calls.
pub(crate) mod sealed {
    use super::*;

    pub trait Sealed: Sized {
        /// Appends the id of every component this names.
        fn name(ids: &mut Vec<EntityId>);

        /// Writes every component this holds.
        fn write(&self, written: &mut Vec<WrittenComponent>) -> Result<(), EncodeError>;

        /// Reads this from `held`, the components of one entity.
        fn read(held: &(impl HeldComponents + ?Sized)) -> Result<Self, ReadError>;
    }
}

impl<C: EnvelopeComponent> sealed::Sealed for C {
    fn name(ids: &mut Vec<EntityId>) {
        ids.push(C::id())
    }

    fn write(&self, written: &mut Vec<WrittenComponent>) -> Result<(), EncodeError> {
        written.push(WrittenComponent::of(self)?);
        Ok(())
    }

    fn read(held: &(impl HeldComponents + ?Sized)) -> Result<Self, ReadError> {
        C::read_properties(&held.properties(C::id()).ok_or(ReadError::MissingComponent { component: C::id() })?)
    }
}

impl<C: EnvelopeComponent> sealed::Sealed for Option<C> {
    fn name(ids: &mut Vec<EntityId>) {
        ids.push(C::id())
    }

    fn write(&self, written: &mut Vec<WrittenComponent>) -> Result<(), EncodeError> {
        match self {
            Some(component) => component.write(written),
            None => Ok(()),
        }
    }

    fn read(held: &(impl HeldComponents + ?Sized)) -> Result<Self, ReadError> {
        held.properties(C::id()).map(|properties| C::read_properties(&properties)).transpose()
    }
}

/// Implements the sealed trait for the tuple of the given members, and for each shorter tuple down
/// to a pair.
macro_rules! components_for_tuples {
    ($first:ident, $($rest:ident),+) => {
        impl<$first: sealed::Sealed, $($rest: sealed::Sealed),+> sealed::Sealed for ($first, $($rest),+) {
            fn name(ids: &mut Vec<EntityId>) {
                $first::name(ids);
                $($rest::name(ids);)+
            }

            #[allow(non_snake_case)]
            fn write(&self, written: &mut Vec<WrittenComponent>) -> Result<(), EncodeError> {
                let ($first, $($rest),+) = self;
                $first.write(written)?;
                $($rest.write(written)?;)+
                Ok(())
            }

            fn read(held: &(impl HeldComponents + ?Sized)) -> Result<Self, ReadError> { Ok(($first::read(held)?, $($rest::read(held)?),+)) }
        }
        components_for_tuples!($($rest),+);
    };
    ($last:ident) => {};
}
components_for_tuples!(A, B, C, D, E, F, G, H, I, J, K, L);

/// The components `components` holds, written in the order of their ids, each once.
pub(crate) fn written<C: ComponentTuple>(components: &C) -> Result<Vec<WrittenComponent>, EncodeError> {
    let mut written = Vec::new();
    components.write(&mut written)?;
    written.sort_by_key(|component| component.id);
    if let Some(pair) = written.windows(2).find(|pair| pair[0].id == pair[1].id) {
        return Err(EncodeError::DuplicateComponent { component: pair[0].id });
    }
    Ok(written)
}

/// Reads `C` from `held`, the components of one entity, honoring the sender's must-understand
/// flags: it refuses, naming them, every flagged component `C` does not name, before it reads any.
pub(crate) fn read<C: ComponentTuple>(held: &(impl HeldComponents + ?Sized)) -> Result<C, ReadError> {
    let not_understood = not_understood::<C>(held);
    if !not_understood.is_empty() {
        return Err(ReadError::NotUnderstood { components: not_understood });
    }
    C::read(held)
}

/// Reads `C` from `held` as `read` does, but leaves the sender's must-understand flags to the
/// caller, to whom it gives the flagged components `C` does not name beside `C`.
pub(crate) fn read_and_not_understood<C: ComponentTuple>(held: &(impl HeldComponents + ?Sized)) -> Result<(C, Vec<EntityId>), ReadError> {
    Ok((C::read(held)?, not_understood::<C>(held)))
}

/// The components of `held` that the sender flagged as must-understand and `C` does not name.
fn not_understood<C: ComponentTuple>(held: &(impl HeldComponents + ?Sized)) -> Vec<EntityId> {
    let mut named = Vec::new();
    C::name(&mut named);
    held.components().filter(|&(id, flagged)| flagged && !named.contains(&id)).map(|(id, _)| id).collect()
}

/// Whether `held` holds component `C`, which claims nothing about the components a reader
/// understands.
pub(crate) fn holds<C: EnvelopeComponent>(held: &(impl HeldComponents + ?Sized)) -> bool {
    held.components().any(|(id, _)| id == C::id())
}
