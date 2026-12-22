# Ankurah Commons

Shared components and property types for applications built on Ankurah. Using the
same component and property entity IDs lets applications agree on what records
mean. Applications compose components on an entity and enforce their own access
policies; recording ownership or a grant does not enforce a policy by itself.

## Using the crate

Enable the namespaces your application uses, or `full` for all namespaces.
`identity` is enabled by default. Depend on an Ankurah release compatible with
the one in this crate's [Cargo.toml](Cargo.toml), so that Cargo builds one
`ankurah` and your contexts and these components share their types.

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
streamed attachments. Components outside `requests` support envelope conversion
through their same minted entity IDs; properties never acquire permanent
numeric identifiers.

The default `stream` feature enables Ankurah's `stream` feature and re-exports
`ankurah::stream` as `ankurah_commons::stream`. The one `Component` derive then
gives each component a stream view beside its Core view, and a component and
its properties have the same minted entity IDs in both. The `requests` feature
adds general request, response, credential and refusal components and enables
`stream`. `full` includes both.

For a browser WASM build, select the JavaScript entropy backend that Ankurah
requires:

```sh
RUSTFLAGS='--cfg getrandom_backend="wasm_js"' cargo check --target wasm32-unknown-unknown --features full,ankurah/wasm
```

### Sending and reading a request

A writer sends each entity to its sink as it is inserted, or collects the bytes
in memory. `finish()` signs the complete stream. When the sender must be a
particular principal, require that its key signed the complete stream, as
`require_final_signature` does below, before acting on the request.

```rust,ignore
use ankurah_commons::{
    property::Ulid,
    requests::Request,
    stream::{Reader, SigningKey, Writer},
};

let signer = SigningKey::from_bytes(&signing_key_bytes);
let writer = Writer::in_memory(&signer);
writer.insert_entry_point(Request { request_id: Ulid::new() }).await?;
let bytes = writer.finish().await?;

let (graph, remaining) = Reader::new(bytes.as_slice()).read_all().await?;
assert!(remaining.is_empty());
graph.require_final_signature(&expected_signer_bytes)?;
let request = graph.entry_point()?.get::<Request>()?;
```

`AuthToken` is declared `#[component(must_understand)]`. A reader that asks for
the `Request` alone is refused when the entity also holds a token; it reads
both together, with `graph.entry_point()?.get::<(Request, AuthToken)>()?`. The
documentation of `ankurah::stream` says how to write to a connection and how
to read a stream while its sender is still writing.

## Adding a component

Keep a component and its semantics together in its namespace. Mint a new
component explicitly with Ankurah's `evpack mint` command and keep its output
beside the declaration. The command is not published on crates.io: it is the
package `ankurah-evpack-cli` of Ankurah's repository. Run it from a checkout of
Ankurah at the tag of the release in this crate's [Cargo.toml](Cargo.toml),
`ankurah-v<version>`. For example:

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

## Moving to another Ankurah release

The id in a block's header is the hash of the creation event the block states.
A release that changes what goes into that hash, as 0.10.0 did, leaves every
header stale, and Ankurah refuses the files when the crate compiles. Make them
anew rather than minting again: keep each block's nonce, timestamp, values and
memberships, and replace only the id in its header with the id of the event the
block states under the new release, which the compiler's error names. A name
such as `$title` stands for the header of the block it names, so a corrected
header changes the events of the blocks that refer to it: repeat until every
file compiles, then give `EDGE_KINDS` the new ids of the kinds of edge. Nothing
is drawn at random, so the result is the same whoever makes it, and two results
compare byte for byte.
