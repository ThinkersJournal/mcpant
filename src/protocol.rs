//! MCPAnt's own protocol core, first slice: the five spec revisions, version negotiation, and classifying a JSON-RPC 2.0
//! message. Written from the spec text and the vendored schemas in `conformance/schemas/`, not from any SDK.

use serde_json::Value;

/// A dated MCP specification revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Revision {
    /// 2024-11-05
    V2024_11_05,
    /// 2025-03-26
    V2025_03_26,
    /// 2025-06-18
    V2025_06_18,
    /// 2025-11-25
    V2025_11_25,
    /// 2026-07-28
    V2026_07_28,
}

impl Revision {
    /// Every revision, oldest first.
    pub const ALL: [Revision; 5] = [
        Revision::V2024_11_05,
        Revision::V2025_03_26,
        Revision::V2025_06_18,
        Revision::V2025_11_25,
        Revision::V2026_07_28,
    ];

    /// The newest revision.
    #[must_use]
    pub fn latest() -> Self {
        Revision::V2026_07_28
    }

    /// The date string sent on the wire.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Revision::V2024_11_05 => "2024-11-05",
            Revision::V2025_03_26 => "2025-03-26",
            Revision::V2025_06_18 => "2025-06-18",
            Revision::V2025_11_25 => "2025-11-25",
            Revision::V2026_07_28 => "2026-07-28",
        }
    }

    /// The revision with this date string, if it is one of the five.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.as_str() == text)
    }
}

/// The revision a server answers `initialize` with when the client asks for `requested`: the same one if the server
/// supports it, otherwise the latest the server supports.
#[must_use]
pub fn negotiate(requested: &str) -> Revision {
    Revision::parse(requested).unwrap_or_else(Revision::latest)
}

/// A JSON-RPC 2.0 message, by what it carries.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Message {
    /// Has a `method` and an `id`: wants an answer.
    Request {
        /// The request id (a string or a number).
        id: Value,
        /// The method name.
        method: String,
        /// The `params`, if any.
        params: Option<Value>,
    },
    /// Has a `method` and no `id`: gets no answer.
    Notification {
        /// The method name.
        method: String,
        /// The `params`, if any.
        params: Option<Value>,
    },
    /// Has an `id` and a `result`.
    Result {
        /// The id of the request answered.
        id: Value,
        /// The `result`.
        result: Value,
    },
    /// Has an `error` (and an `id`, or `null` when the request id could not be read).
    Error {
        /// The id of the request answered, or `Null`.
        id: Value,
        /// The error's `code`.
        code: i64,
        /// The error's `message`.
        message: String,
    },
}

/// Why a value is not a JSON-RPC 2.0 message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotAMessage(pub String);

impl Message {
    /// Classify `value`.
    ///
    /// # Errors
    /// The value is not an object with `"jsonrpc": "2.0"` and the members one of the four shapes needs.
    pub fn parse(value: &Value) -> Result<Self, NotAMessage> {
        let bad = |why: &str| Err(NotAMessage(why.to_owned()));
        let Some(obj) = value.as_object() else {
            return bad("not an object");
        };
        if obj.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
            return bad("`jsonrpc` is not \"2.0\"");
        }
        let id = obj.get("id");
        if let Some(id) = id
            && !(id.is_string() || id.is_i64() || id.is_u64() || id.is_null())
        {
            return bad("`id` is not a string, an integer or null");
        }
        let has = |k: &str| obj.contains_key(k);
        match (has("method"), has("result"), has("error")) {
            (true, false, false) => {
                let Some(method) = obj["method"].as_str() else {
                    return bad("`method` is not a string");
                };
                let params = obj.get("params").cloned();
                match id {
                    Some(id) if !id.is_null() => Ok(Message::Request {
                        id: id.clone(),
                        method: method.to_owned(),
                        params,
                    }),
                    Some(_) => bad("a request's `id` is null"),
                    None => Ok(Message::Notification {
                        method: method.to_owned(),
                        params,
                    }),
                }
            }
            (false, true, false) => match id {
                Some(id) if !id.is_null() => Ok(Message::Result {
                    id: id.clone(),
                    result: obj["result"].clone(),
                }),
                _ => bad("a result needs a non-null `id`"),
            },
            (false, false, true) => {
                let e = &obj["error"];
                let (Some(code), Some(message)) = (
                    e.get("code").and_then(Value::as_i64),
                    e.get("message").and_then(Value::as_str),
                ) else {
                    return bad("`error` needs an integer `code` and a string `message`");
                };
                Ok(Message::Error {
                    id: id.cloned().unwrap_or(Value::Null),
                    code,
                    message: message.to_owned(),
                })
            }
            _ => bad("exactly one of `method`, `result`, `error` is required"),
        }
    }
}
