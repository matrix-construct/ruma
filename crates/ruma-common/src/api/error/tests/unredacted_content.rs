use serde_json::{from_value as from_json_value, json, to_value as to_json_value};

use crate::api::error::{ErrorCode, ErrorKind, StandardErrorBody};

#[test]
fn deleted_content_error_preserves_its_wire_code() {
    let kind = ErrorKind::UnstableUnredactedContentDeleted;
    let code = "FI.MAU.MSC2815_UNREDACTED_CONTENT_DELETED";
    let body = json!({ "errcode": code, "error": "The original content is gone." });
    let deserialized: StandardErrorBody = from_json_value(body.clone()).unwrap();
    let errcode: ErrorCode = from_json_value(json!(code)).unwrap();

    assert_eq!(deserialized.kind, kind);
    assert_eq!(kind.errcode().as_str(), code);
    assert_eq!(errcode.as_str(), code);
    assert_eq!(to_json_value(deserialized).unwrap(), body);
    assert_eq!(to_json_value(kind).unwrap(), json!({ "errcode": code }));
}
