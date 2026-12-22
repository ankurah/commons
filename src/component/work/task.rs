use crate::component::prelude::*;

use crate::support::string_enum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, strum::Display, strum::EnumString)]
#[strum(serialize_all = "snake_case")]
pub enum TaskStatus {
    Open,
    InProgress,
    Done,
    Cancelled,
}
string_enum!(TaskStatus);

/// A piece of work someone can pick up and finish.
///
/// What it is called is `Title`, what is to be done is `Description`, why it
/// is to be done is `Reason`, what shows that it is done is
/// `AcceptanceCriteria`, how urgent it is is `Priority`, and its labels are
/// `Labels`, all on the same entity.
///
/// Who filed it is `Created`, whom it waits on is `Assignment`, whether it
/// was accepted when proposed is `Acceptance`, when it can be acted on is
/// `Deferred`, and how it ended is `Closed`, all on the same entity. Each
/// hand-in of it is a `Submission` of its own.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "task.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Task {
    #[active_type(LWW)]
    pub status: TaskStatus,
    /// The reason the task is on hold. Set means held.
    #[active_type(LWW)]
    pub hold: Option<String>,
}
