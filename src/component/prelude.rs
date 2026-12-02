//! What a component's source starts from: Ankurah's `Component` derive and reference types,
//! serde's derives, and the value types a property can have. A component imports by name
//! only the other components it refers to, so that its source shows what it depends on.

// Which of these a build uses depends on the namespaces it enables.
#![allow(unused_imports)]

pub(crate) use ankurah::{
    property::{Json, Ref},
    Component,
};
pub(crate) use serde::{Deserialize, Serialize};

pub(crate) use crate::property::{
    ankurah_patch::{DynRef, Identity, RefList, RefMap, SnapshotRef, Timestamp},
    measure,
};
