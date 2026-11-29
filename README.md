# Ankurah Commons

Shared component definitions for applications built on Ankurah. Using the same
components and property IDs lets applications agree on what their records mean.

A component describes one aspect of an entity. A part is its own component when
some entities carry it and others do not, or when several kinds of record share it.
Applications compose components on an entity and enforce their own authorization
policies. Recording ownership or a grant does not enforce that policy by itself.

Component definitions live under `src/component/`, with their minted `.akev`
files beside them. Reusable property value types live under `src/property/`;
for example, a component can declare a field of type `property::measure::Distance`.

## Using the crate

The crate currently depends on an unreleased Ankurah revision. Consumers must use
the same revision listed in [Cargo.toml](Cargo.toml) so their Ankurah types match.

Enable the namespace features your application uses. `identity` is enabled by
default; `full` enables every namespace. Features select what is compiled, while
all builds use the same minted IDs. The optional `jiff` feature adds
checked conversions between the timestamp property and `jiff::Timestamp`.

After initializing a durable node, seed it with the mint of every component the
application uses, before creating, reading, querying or otherwise binding any of them:

```rust
use ankurah_commons::{identity::Principal, scopes::Scope, seed, Minted};

seed(&node, &[Principal::MINT, Scope::MINT]).await?;
```

Seeding imports those components' definitions, which are kept in this repository. It is
safe to repeat at each startup, and with more components than before. Without it, a
component cannot resolve its declared ID.

Every component is marked `no_ffi`, so the derive generates no JavaScript or Swift
bindings for it. The crate depends on neither binding library, so without the mark
it would not compile in a build that turns on Ankurah's `wasm` or `uniffi` derive.

## Shared identities

Each component's Rust declaration sits beside an `.akev` file containing the creation
events for its component and property definitions: its mint. The declaration names
those entities with `#[model(id = "...")]` and `#[property(id = "...")]`, and a
`minted!` line after the struct ties the two together.

Those IDs come from the kept events, not from a local registration or a field's
position. Every node seeded with a component's mint therefore binds the same
definitions. A mint is unsigned; this repository is its source of trust. The
definitions are still draft.

The [`akev` module](src/akev/mod.rs) documents the event format, and the
[`minted` module](src/minted.rs) what a mint is and the limits on changing definitions.

## Adding or changing a component

Keep the definition and its semantics together in its namespace, and export it from
the namespace module. For a new namespace, expose its module in
[component/mod.rs](src/component/mod.rs), add its Cargo feature, and include that
feature in `full`. Label a new component `org.ankurah.commons.<namespace>.<name>`.

Give the struct its mint where it is declared. Create an empty `.akev` file beside
its source, and after the struct write:

```rust
crate::minted::minted!(Expiry, "expiry.akev");
```

That line also gives the struct a test, which fails until the file states exactly
what the struct declares. Run that one test with `ANKURAH_COMMONS_MINT` set, and it
writes the file:

```sh
ANKURAH_COMMONS_MINT=1 cargo test --all-features expiry::mint
```

The failure prints the `#[model(id = "...")]` and `#[property(id = "...")]`
attributes to add to the struct. With them the test passes.

A struct whose declaration changes is minted the same way: the events it still needs
keep their IDs, and only what changed is drawn anew. Nothing mints the whole crate.
Review a declaration and its mint together.

## Temporary Ankurah support

[ankurah_patch](src/property/ankurah_patch.rs) contains foundational property types
that belong upstream in Ankurah. Their encoding and limitations are documented
with the types. Existing imports through `ankurah_patch` and directly through
`property`, such as `property::Timestamp`, remain available.
