//! Published language of Balto: the serializable commands and events that interfaces and the runtime exchange (ADR-0009, ADR-0012).
//!
//! Interfaces send [`Command`]s to the runtime and receive [`Event`]s from it. This crate depends only on `serde`, so any
//! interface can use it without pulling in the runtime ([ADR-0011]). The JSON form of every type is described in [ADR-0020].
//!
//! [ADR-0011]: https://github.com/JSisques/balto/blob/main/docs/decisions/0011-ddd-and-hexagonal-workspace-layout.md
//! [ADR-0020]: https://github.com/JSisques/balto/blob/main/docs/decisions/0020-wire-format-of-the-protocol.md

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Identifies a session. Defined by [ADR-0012].
///
/// [ADR-0012]: https://github.com/JSisques/balto/blob/main/docs/decisions/0012-protocol-commands-and-events.md
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SessionId(pub String);

/// Identifies an approval request, so a [`Command::ReplyApproval`] answers exactly one [`EventKind::ApprovalRequested`].
/// Defined by [ADR-0012].
///
/// [ADR-0012]: https://github.com/JSisques/balto/blob/main/docs/decisions/0012-protocol-commands-and-events.md
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RequestId(pub String);

/// Identifies a tool call, so [`EventKind::ToolCallFinished`] can be matched with its [`EventKind::ToolCallRequested`].
/// Defined by [ADR-0020].
///
/// [ADR-0020]: https://github.com/JSisques/balto/blob/main/docs/decisions/0020-wire-format-of-the-protocol.md
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ToolCallId(pub String);

/// Milliseconds since the Unix epoch, in UTC. Defined by [ADR-0020].
///
/// [ADR-0020]: https://github.com/JSisques/balto/blob/main/docs/decisions/0020-wire-format-of-the-protocol.md
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(pub u64);

/// A message from an interface to the runtime. Defined by [ADR-0012].
///
/// [ADR-0012]: https://github.com/JSisques/balto/blob/main/docs/decisions/0012-protocol-commands-and-events.md
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    /// Open a session on a directory with a model.
    StartSession { workspace: PathBuf, model: String },
    /// A user message.
    SendPrompt { session: SessionId, text: String },
    /// Answer an approval request.
    ReplyApproval {
        request: RequestId,
        decision: ApprovalDecision,
    },
    /// Stop the current turn.
    Cancel { session: SessionId },
    /// Stop the runtime.
    Shutdown,
}

/// The answer to an approval request. Defined by [ADR-0012], with the scope of [ADR-0018].
///
/// [ADR-0012]: https://github.com/JSisques/balto/blob/main/docs/decisions/0012-protocol-commands-and-events.md
/// [ADR-0018]: https://github.com/JSisques/balto/blob/main/docs/decisions/0018-scope-of-an-always-approval.md
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ApprovalDecision {
    /// Run this call only.
    Once,
    /// Run this call and every later one the scope covers, until the session ends. `scope` is the one the user
    /// accepted, possibly edited.
    AlwaysThisSession { scope: ApprovalScope },
    /// Do not run the call.
    Reject,
}

/// What an "always" approval covers. Defined by [ADR-0018].
///
/// [ADR-0018]: https://github.com/JSisques/balto/blob/main/docs/decisions/0018-scope-of-an-always-approval.md
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ApprovalScope {
    /// Shell commands matching a pattern such as `cargo test *`.
    Shell { pattern: String },
    /// The same file-writing tool on any path inside the workspace.
    Workspace,
}

/// A message from the runtime to an interface. Defined by [ADR-0012].
///
/// Every event carries its session, a sequence number that grows by one per event within the session, and the time it
/// was emitted.
///
/// [ADR-0012]: https://github.com/JSisques/balto/blob/main/docs/decisions/0012-protocol-commands-and-events.md
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub session_id: SessionId,
    pub sequence: u64,
    pub timestamp: Timestamp,
    #[serde(flatten)]
    pub kind: EventKind,
}

/// What an [`Event`] reports. Defined by [ADR-0012], with the approval scope of [ADR-0018].
///
/// [ADR-0012]: https://github.com/JSisques/balto/blob/main/docs/decisions/0012-protocol-commands-and-events.md
/// [ADR-0018]: https://github.com/JSisques/balto/blob/main/docs/decisions/0018-scope-of-an-always-approval.md
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EventKind {
    /// The session is ready: model and MCP servers connected.
    SessionStarted,
    /// The agent starts working on a prompt.
    TurnStarted,
    /// A streamed fragment of the answer.
    TextDelta { text: String },
    /// A streamed fragment of the model's reasoning, when the model emits it separately.
    ReasoningDelta { text: String },
    /// The model asks for a tool. `args` is the JSON text of the arguments, as the model produced it.
    ToolCallRequested {
        call: ToolCallId,
        tool: String,
        args: String,
    },
    /// The tool call needs the user's approval. `scope` is the one "always" would cover, or `None` when "always" is
    /// not offered.
    ApprovalRequested {
        request: RequestId,
        call: ToolCallId,
        tool: String,
        args: String,
        scope: Option<ApprovalScope>,
    },
    /// The tool call ended.
    ToolCallFinished {
        call: ToolCallId,
        result: ToolCallResult,
        output: String,
    },
    /// Tokens used, when the server reports them.
    Usage { input: u64, output: u64 },
    /// The turn ended.
    TurnFinished { reason: TurnFinishReason },
    /// A failure of the model, a tool, or an MCP server. `recoverable` is true when the session can go on.
    Error { recoverable: bool, message: String },
}

/// How a tool call ended. Defined by [ADR-0012].
///
/// [ADR-0012]: https://github.com/JSisques/balto/blob/main/docs/decisions/0012-protocol-commands-and-events.md
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolCallResult {
    Ok,
    Error,
}

/// Why a turn ended. Defined by [ADR-0012].
///
/// [ADR-0012]: https://github.com/JSisques/balto/blob/main/docs/decisions/0012-protocol-commands-and-events.md
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnFinishReason {
    Completed,
    IterationLimit,
    Cancelled,
    Failed,
}
