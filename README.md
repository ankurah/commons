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

Commons uses Ankurah's `core` feature for queries and transactions. The
default `envelope` feature enables Ankurah's envelope views and re-exports
its streaming and signing APIs. The `requests` feature adds request, response,
credential and refusal components and enables `envelope`. `full` includes both.

The same `Component` derive generates `NameView`, `NameMut` and `NameEnvelopeView`.
To read an envelope, retain the decoded graph in an `Arc` and call
`graph.view::<Name>(target)`. Await a reference field to follow it within the
graph, or call `materialize()` to get the plain component. Envelope views are
read-only. Use the envelope writer to add components.

An envelope writes to the supplied asynchronous sink as operations are awaited.
A `Vec<u8>` sink opts into buffering. Finish returns the sink after signing the
complete envelope; receiving code must require the expected final signer before
acting on its content:

```rust,ignore
use ankurah_commons::{
    envelope::{self, SigningKey},
    property::Ulid,
    requests::Request,
};
use futures::io::Cursor;

let signer = SigningKey::from_bytes(&signing_key_bytes);
let writer = envelope::Writer::in_memory(&signer);
writer.insert_entry_point(None, Request { request_id: Ulid::new() }).await?;
let bytes = writer.finish().await?;
let (graph, _) = envelope::Reader::new(Cursor::new(bytes)).read_all().await?;
graph.require_final_signature(&expected_signer_bytes)?;
let (request,) = graph.entry_point()?.get::<(Request,)>()?;
```

`Reader::next` exposes incremental events; `read_all` explicitly materializes the
graph. Anonymous entity references are local to that graph and cannot be stored
in Core as durable references. Required components use
`#[component(must_understand)]`; selecting a tuple that omits one is refused.

### Review dependency

This migration depends on the accompanying Ankurah streaming-envelope branch.
Its changes have not been committed yet, so `Cargo.toml` retains the previously
published revision. Local review uses a Cargo patch configuration outside this
repository. Before final staging or merging, replace both Ankurah git revisions
with the reviewed upstream commit, regenerate `Cargo.lock` without that patch,
and remove this temporary review note. The old Commons envelope wire format is
not the new streaming format; downstream transports must migrate explicitly.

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
