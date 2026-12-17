//! Every command and event survives a round trip through `serde_json` unchanged.

use std::path::PathBuf;

use balto_protocol::{
    ApprovalDecision, ApprovalScope, Command, Event, EventKind, RequestId, SessionId, Timestamp,
    ToolCallId, ToolCallResult, TurnFinishReason,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

fn assert_round_trip<T>(value: T)
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(&value).expect("serializes");
    let back: T = serde_json::from_str(&json).expect("deserializes");
    assert_eq!(back, value, "round trip changed the value; JSON was {json}");
}

fn session() -> SessionId {
    SessionId("ses_1".into())
}

fn shell_scope() -> ApprovalScope {
    ApprovalScope::Shell {
        pattern: "cargo test *".into(),
    }
}

#[test]
fn every_command_round_trips() {
    let commands = [
        Command::StartSession {
            workspace: PathBuf::from("/home/user/project"),
            model: "qwen3-coder".into(),
        },
        Command::SendPrompt {
            session: session(),
            text: "Run the tests".into(),
        },
        Command::ReplyApproval {
            request: RequestId("req_1".into()),
            decision: ApprovalDecision::Once,
        },
        Command::ReplyApproval {
            request: RequestId("req_2".into()),
            decision: ApprovalDecision::AlwaysThisSession {
                scope: shell_scope(),
            },
        },
        Command::ReplyApproval {
            request: RequestId("req_3".into()),
            decision: ApprovalDecision::AlwaysThisSession {
                scope: ApprovalScope::Workspace,
            },
        },
        Command::ReplyApproval {
            request: RequestId("req_4".into()),
            decision: ApprovalDecision::Reject,
        },
        Command::Cancel { session: session() },
        Command::Shutdown,
    ];
    for command in commands {
        assert_round_trip(command);
    }
}

#[test]
fn every_event_round_trips() {
    let call = || ToolCallId("call_1".into());
    let args = r#"{"command":"cargo test -p balto-session"}"#.to_string();
    let kinds = [
        EventKind::SessionStarted,
        EventKind::TurnStarted,
        EventKind::TextDelta {
            text: "Hello".into(),
        },
        EventKind::ReasoningDelta {
            text: "The user wants".into(),
        },
        EventKind::ToolCallRequested {
            call: call(),
            tool: "shell".into(),
            args: args.clone(),
        },
        EventKind::ApprovalRequested {
            request: RequestId("req_1".into()),
            call: call(),
            tool: "shell".into(),
            args: args.clone(),
            scope: Some(shell_scope()),
        },
        EventKind::ApprovalRequested {
            request: RequestId("req_2".into()),
            call: call(),
            tool: "write_file".into(),
            args: r#"{"path":"/home/user/.ssh/config"}"#.into(),
            scope: None,
        },
        EventKind::ToolCallFinished {
            call: call(),
            result: ToolCallResult::Ok,
            output: "test result: ok".into(),
        },
        EventKind::ToolCallFinished {
            call: call(),
            result: ToolCallResult::Error,
            output: "exit code 101".into(),
        },
        EventKind::Usage {
            input: 1_200,
            output: u64::MAX,
        },
        EventKind::TurnFinished {
            reason: TurnFinishReason::Completed,
        },
        EventKind::TurnFinished {
            reason: TurnFinishReason::IterationLimit,
        },
        EventKind::TurnFinished {
            reason: TurnFinishReason::Cancelled,
        },
        EventKind::TurnFinished {
            reason: TurnFinishReason::Failed,
        },
        EventKind::Error {
            recoverable: true,
            message: "MCP server disconnected".into(),
        },
    ];
    for (sequence, kind) in kinds.into_iter().enumerate() {
        assert_round_trip(Event {
            session_id: session(),
            sequence: sequence as u64,
            timestamp: Timestamp(1_797_465_600_000),
            kind,
        });
    }
}

#[test]
fn event_json_is_flat_and_tagged() {
    let event = Event {
        session_id: session(),
        sequence: 7,
        timestamp: Timestamp(1_797_465_600_000),
        kind: EventKind::TextDelta { text: "Hi".into() },
    };
    let json = serde_json::to_value(&event).expect("serializes");
    assert_eq!(
        json,
        serde_json::json!({
            "session_id": "ses_1",
            "sequence": 7,
            "timestamp": 1_797_465_600_000_u64,
            "type": "text_delta",
            "text": "Hi"
        })
    );
}

#[test]
fn command_json_is_tagged() {
    let command = Command::ReplyApproval {
        request: RequestId("req_1".into()),
        decision: ApprovalDecision::AlwaysThisSession {
            scope: shell_scope(),
        },
    };
    let json = serde_json::to_value(&command).expect("serializes");
    assert_eq!(
        json,
        serde_json::json!({
            "type": "reply_approval",
            "request": "req_1",
            "decision": {
                "type": "always_this_session",
                "scope": { "type": "shell", "pattern": "cargo test *" }
            }
        })
    );
}
