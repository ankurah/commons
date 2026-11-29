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
default; `full` enables every namespace. Features select what is compiled and
seeded, while all builds use the same minted IDs. The optional `jiff` feature adds
checked conversions between the timestamp property and `jiff::Timestamp`.

After initializing a durable node, seed it before creating, reading, querying or
otherwise binding any Commons component:

```rust
ankurah_commons::seed(&node).await?;
```

Seeding imports the definitions kept in this repository. It is safe to repeat at
each startup, including when a later build enables more namespaces. Without the
seed, a component cannot resolve its declared ID.

Every component is marked `no_ffi`, so the derive generates no JavaScript or Swift
bindings for it. The crate depends on neither binding library, so without the mark
it would not compile in a build that turns on Ankurah's `wasm` or `uniffi` derive.

## Shared identities

Each component's Rust declaration sits beside an `.akev` file containing the
creation events for its component and property definitions. The declaration names
those entities with `#[model(id = "...")]` and `#[property(id = "...")]`.

Those IDs come from the kept events, not from a local registration or a field's
position. Every seeded node therefore binds the same definitions. The mint is
unsigned; this repository is its source of trust. The definitions are still draft.

The [mint documentation](mint/README.md) explains the event format, how IDs are
preserved, what verification establishes, and the limits on changing definitions.

## Adding or changing a component

Keep the definition and its semantics together in its namespace. Register it in
the namespace module and [namespace inventory](src/namespaces.rs). For a new
namespace, expose its module in [component/mod.rs](src/component/mod.rs), add its
Cargo feature, and include that feature in `full`, which the mint tool enables.
Then mint its definitions:

```sh
cargo run -p ankurah-commons-mint -- mint
```

Add a new component's generated `.akev` file to [the seed inventory](src/seed.rs),
and check the result:

```sh
cargo run -p ankurah-commons-mint -- verify
cargo test --workspace --all-features
```

Review changes to declarations and generated identities together. Minting unchanged
declarations preserves their events and IDs.

## Temporary Ankurah support

[ankurah_patch](src/property/ankurah_patch.rs) contains foundational property types
that belong upstream in Ankurah. Their encoding and limitations are documented
with the types. Existing imports through `ankurah_patch` and directly through
`property`, such as `property::Timestamp`, remain available.
