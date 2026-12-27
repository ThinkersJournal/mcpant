//! The protocol core's first slice, checked against the spec text (version negotiation, JSON-RPC 2.0 shapes) and, as an
//! oracle, against rmcp's list of known revisions. Differences from rmcp are asserted by name, never silently reconciled.
#![cfg(feature = "protocol")]

use mcpant::protocol::{Message, Revision, negotiate};
use serde_json::{Value, json};

#[test]
fn the_five_revisions_round_trip_through_their_dates() {
    let dates = [
        "2024-11-05",
        "2025-03-26",
        "2025-06-18",
        "2025-11-25",
        "2026-07-28",
    ];
    assert_eq!(Revision::ALL.len(), 5);
    for (rev, date) in Revision::ALL.iter().zip(dates) {
        assert_eq!(rev.as_str(), date);
        assert_eq!(Revision::parse(date), Some(*rev));
    }
    assert_eq!(Revision::parse("2025-11-26"), None);
    assert_eq!(Revision::parse(""), None);
}

#[test]
fn all_is_oldest_first_and_latest_is_the_last() {
    let mut sorted = Revision::ALL;
    sorted.sort();
    assert_eq!(sorted, Revision::ALL);
    assert_eq!(Revision::latest(), *Revision::ALL.last().unwrap());
}

/// Spec, lifecycle, version negotiation: "If the server supports the requested protocol version, it MUST respond with
/// the same version. Otherwise, the server MUST respond with another protocol version it supports. This SHOULD be the
/// latest protocol version supported by the server."
#[test]
fn a_supported_version_is_answered_with_itself() {
    for rev in Revision::ALL {
        assert_eq!(negotiate(rev.as_str()), rev);
    }
}

#[test]
fn an_unsupported_version_is_answered_with_the_latest() {
    assert_eq!(negotiate("2099-01-01"), Revision::latest());
    assert_eq!(negotiate("1999-01-01"), Revision::latest());
    assert_eq!(negotiate("not a date"), Revision::latest());
}

#[test]
fn a_request_has_a_method_and_an_id_of_either_kind() {
    let m = Message::parse(&json!({"jsonrpc":"2.0","id":7,"method":"tools/list","params":{"a":1}}))
        .unwrap();
    assert_eq!(
        m,
        Message::Request {
            id: json!(7),
            method: "tools/list".into(),
            params: Some(json!({"a":1}))
        }
    );
    let s = Message::parse(&json!({"jsonrpc":"2.0","id":"x","method":"ping"})).unwrap();
    assert_eq!(
        s,
        Message::Request {
            id: json!("x"),
            method: "ping".into(),
            params: None
        }
    );
}

#[test]
fn a_notification_has_a_method_and_no_id() {
    let m = Message::parse(&json!({"jsonrpc":"2.0","method":"notifications/initialized"})).unwrap();
    assert_eq!(
        m,
        Message::Notification {
            method: "notifications/initialized".into(),
            params: None
        }
    );
}

#[test]
fn a_result_has_an_id_and_a_result() {
    let m = Message::parse(&json!({"jsonrpc":"2.0","id":1,"result":{}})).unwrap();
    assert_eq!(
        m,
        Message::Result {
            id: json!(1),
            result: json!({})
        }
    );
}

#[test]
fn an_error_carries_code_and_message_and_may_have_a_null_id() {
    let m = Message::parse(
        &json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
    )
    .unwrap();
    assert_eq!(
        m,
        Message::Error {
            id: Value::Null,
            code: -32700,
            message: "Parse error".into()
        }
    );
    let n = Message::parse(&json!({"jsonrpc":"2.0","id":3,"error":{"code":-32601,"message":"no"}}))
        .unwrap();
    assert_eq!(
        n,
        Message::Error {
            id: json!(3),
            code: -32601,
            message: "no".into()
        }
    );
}

#[test]
fn values_that_are_not_messages_are_refused() {
    let bad = [
        json!([]),
        json!("x"),
        json!({}),
        json!({"id":1,"method":"m"}),
        json!({"jsonrpc":"1.0","id":1,"method":"m"}),
        json!({"jsonrpc":"2.0","id":1}),
        json!({"jsonrpc":"2.0","id":1,"method":5}),
        json!({"jsonrpc":"2.0","id":1.5,"method":"m"}),
        json!({"jsonrpc":"2.0","id":1,"result":{},"error":{"code":1,"message":"m"}}),
        json!({"jsonrpc":"2.0","id":1,"error":{"code":"x","message":"m"}}),
        json!({"jsonrpc":"2.0","id":1,"error":{"code":1}}),
        json!({"jsonrpc":"2.0","result":{}}),
    ];
    for v in bad {
        assert!(Message::parse(&v).is_err(), "accepted {v}");
    }
}

#[test]
fn a_null_id_is_refused_on_a_request_and_on_a_result() {
    let null_request = Message::parse(&json!({"jsonrpc":"2.0","id":null,"method":"m"}));
    let null_result = Message::parse(&json!({"jsonrpc":"2.0","id":null,"result":{}}));
    assert!(null_request.is_err(), "a request with a null id was accepted: {null_request:?}");
    assert!(null_result.is_err(), "a result with a null id was accepted: {null_result:?}");
}

#[test]
fn negative_and_very_large_integer_ids_are_ids() {
    for id in [json!(-1), json!(i64::MIN), json!(u64::MAX)] {
        let m = Message::parse(&json!({"jsonrpc":"2.0","id":id.clone(),"method":"m"}));
        assert_eq!(
            m,
            Ok(Message::Request { id: id.clone(), method: "m".into(), params: None }),
            "id {id}"
        );
    }
}

/// Oracle: rmcp's revision list. Both must name the same five dates; if rmcp adds or drops one this test names it.
#[cfg(feature = "backend")]
#[test]
fn rmcp_knows_the_same_revisions() {
    let rmcp: Vec<String> = rmcp::model::ProtocolVersion::KNOWN_VERSIONS
        .iter()
        .map(|v| v.as_str().to_owned())
        .collect();
    let ours: Vec<String> = Revision::ALL
        .iter()
        .map(|r| r.as_str().to_owned())
        .collect();
    let mut rmcp_sorted = rmcp.clone();
    rmcp_sorted.sort();
    assert_eq!(rmcp_sorted, ours, "rmcp lists {rmcp:?}");
}
