use http::{Response as HttpResponse, StatusCode, header::CONTENT_TYPE};
use ruma_common::api::{IncomingResponseExt, OutgoingResponseExt};

use super::v3::Response;

#[test]
fn created_response_is_201_with_an_empty_object() {
    let parsed = round_trip(Response::created(), StatusCode::CREATED);

    assert!(parsed.created);
}

#[test]
fn no_activation_response_is_200_with_an_empty_object() {
    let parsed = round_trip(Response::new(), StatusCode::OK);

    assert!(!parsed.created);
}

fn round_trip(response: Response, status: StatusCode) -> Response {
    let response = response.try_into_http_response::<Vec<u8>>().unwrap();

    assert_eq!(response.status(), status);
    assert_eq!(response.headers()[CONTENT_TYPE], "application/json");
    assert_eq!(response.body(), b"{}");

    let (parts, body) = response.into_parts();

    Response::try_from_http_response(HttpResponse::from_parts(parts, body.as_slice())).unwrap()
}
