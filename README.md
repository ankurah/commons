# Ankurah Commons

Shared components and property types for applications built on Ankurah. Using the
same component and property entity IDs lets applications agree on what records
mean. Applications compose components on an entity and enforce their own access
policies; recording ownership or a grant does not enforce a policy by itself.

## Using the crate

Enable the namespaces your application uses, or `full` for all namespaces.
`identity` is enabled by default. Use the same Ankurah revision as this crate's
[Cargo.toml](Cargo.toml), so your contexts and these components share their types.

Each component names a checked-in `.evpack` file beside its source. Ankurah reads
those creation events at compile time and installs them locally when the
component is first used, on durable and ephemeral nodes alike. There is no seed
call or list of components for an application to maintain. Bundled records, such
as the kinds of edge, are installed with their component's definitions.

The default `no-ffi` feature keeps these components as Rust types even when an
application enables Ankurah's JavaScript or Swift bindings. They remain usable
from Rust code compiled to WebAssembly. The optional `jiff` feature adds checked
conversions between the timestamp property and `jiff::Timestamp`.

The `envelope` feature adds byte-preserving component envelopes, signatures and
streamed attachments. The `requests` feature adds general request, response,
credential and refusal components and enables envelopes. `full` includes both.
Components support envelope conversion through their same minted entity IDs;
properties never acquire permanent numeric identifiers.

For a browser WASM build, select the JavaScript entropy backend required by the
pinned Ankurah revision:

```sh
RUSTFLAGS='--cfg getrandom_backend="wasm_js"' cargo check --target wasm32-unknown-unknown --features full,ankurah/wasm
```

## Adding a component

Keep a component and its semantics together in its namespace. Mint a new
component explicitly with Ankurah's `evpack mint` command and keep its output
beside the declaration. For example, from an Ankurah checkout:

```sh
cargo run -p ankurah-evpack-cli -- mint \
  --label org.ankurah.commons.example.title --name Title \
  --property text:lww:string --out title.evpack
```

Then name that file in the declaration:

```rust,ignore
#[derive(Component, Debug, Clone)]
#[component(mint = "title.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Title {
    #[active_type(LWW)]
    pub text: String,
}
```

The file supplies the label and every entity ID. A build never creates or
rewrites it. The command refuses to replace an existing output file, and a new
invocation creates new identities: preserve existing definition events when
extending a component. Review the declaration and its mint together.

Component definitions live under `src/component/`; reusable property types live
under `src/property/`. The latter includes temporary Ankurah support in
`ankurah_patch`. Those types document their stored encodings so they can move
upstream without changing records.
