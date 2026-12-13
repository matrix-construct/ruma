use http::{Response, StatusCode};
use serde_json::{
    from_slice as from_json_slice, from_value as from_json_value, json, to_value as to_json_value,
};

use crate::api::{
    EndpointError, OutgoingResponseExt,
    error::{Error, ErrorBody, ErrorCode, ErrorKind, StandardErrorBody},
};

const CODES: [(ErrorKind, &str); 4] = [
    (ErrorKind::ExpiredActivationToken, "M_EXPIRED_ACTIVATION_TOKEN"),
    (ErrorKind::UnknownActivationToken, "M_UNKNOWN_ACTIVATION_TOKEN"),
    (ErrorKind::UnstableExpiredActivationToken, "ORG.MATRIX.MSC4174_EXPIRED_ACTIVATION_TOKEN"),
    (ErrorKind::UnstableUnknownActivationToken, "ORG.MATRIX.MSC4174_UNKNOWN_ACTIVATION_TOKEN"),
];

const MESSAGE: &str = "The activation token was not accepted.";

#[test]
fn errors_preserve_each_wire_code() {
    for (kind, code) in CODES {
        let body = json!({ "errcode": code, "error": MESSAGE });
        let deserialized: StandardErrorBody = from_json_value(body.clone()).unwrap();
        let errcode: ErrorCode = from_json_value(json!(code)).unwrap();

        assert_eq!(deserialized.kind, kind);
        assert_eq!(kind.errcode().as_str(), code);
        assert_eq!(errcode.as_str(), code);
        assert_eq!(to_json_value(deserialized).unwrap(), body);
        assert_eq!(to_json_value(kind).unwrap(), json!({ "errcode": code }));
    }
}

#[test]
fn http_errors_round_trip() {
    for (kind, code) in CODES {
        let body = StandardErrorBody::new(kind.clone(), MESSAGE.into());
        let error = Error::new(StatusCode::BAD_REQUEST, ErrorBody::Standard(body));
        let response: Response<Vec<u8>> = error.try_into_http_response().unwrap();
        let decoded: StandardErrorBody = from_json_slice(response.body()).unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(to_json_value(decoded).unwrap(), json!({ "errcode": code, "error": MESSAGE }));

        let (parts, body) = response.into_parts();
        let parsed = Error::from_http_response(Response::from_parts(parts, body.as_slice()));

        assert_eq!(parsed.error_kind(), Some(&kind));
    }
}
