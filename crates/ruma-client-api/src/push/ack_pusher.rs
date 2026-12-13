//! Acknowledge a pusher's activation token.
//!
//! `POST /_matrix/client/*/pushers/ack`

pub mod unstable {
    //! The unstable endpoint from [MSC4174].
    //!
    //! [MSC4174]: https://github.com/matrix-org/matrix-spec-proposals/pull/4174

    use ruma_common::{
        api::{auth_scheme::AccessToken, request, response},
        metadata,
    };

    metadata! {
        method: POST,
        rate_limited: false,
        authentication: AccessToken,
        history: {
            unstable("org.matrix.msc4174") => "/_matrix/client/unstable/org.matrix.msc4174/pushers/ack",
        }
    }

    /// Request type for the `ack_pusher` endpoint.
    ///
    /// The client sends the token it received in the pusher's activation push. An unknown
    /// `app_id` is refused with `M_NOT_FOUND`, and a token that does not match or has expired
    /// with one of the activation token errors.
    #[request]
    pub struct Request {
        /// The `app_id` of the pusher the token was sent to.
        pub app_id: String,

        /// The activation token the pusher received.
        pub ack_token: String,
    }

    /// Response type for the `ack_pusher` endpoint.
    ///
    /// The pusher is activated, and the body is an empty JSON object.
    #[response]
    #[derive(Default)]
    pub struct Response {}

    impl Request {
        /// Creates a new `Request` acknowledging the given token for the given pusher.
        ///
        /// `app_id` names the pusher, as it was registered with `set_pusher`.
        pub fn new(app_id: String, ack_token: String) -> Self {
            Self { app_id, ack_token }
        }
    }

    impl Response {
        /// Creates an empty `Response`.
        ///
        /// A server answers with it once the token has activated the pusher.
        pub fn new() -> Self {
            Self {}
        }
    }
}

#[cfg(all(test, feature = "client", feature = "server"))]
mod tests {
    use std::borrow::Cow;

    use http::{
        Method, Request as HttpRequest, Response as HttpResponse, StatusCode,
        header::{AUTHORIZATION, CONTENT_TYPE},
    };
    use ruma_common::api::{
        IncomingRequestExt as _, IncomingResponseExt as _, MatrixVersion, OutgoingRequestExt as _,
        OutgoingResponseExt as _, SupportedVersions, auth_scheme::SendAccessToken,
    };
    use serde_json::{Value as JsonValue, json};

    use super::unstable::{Request, Response};

    #[test]
    fn ack_request_round_trips_on_the_unstable_path() {
        let supported = SupportedVersions {
            versions: [MatrixVersion::V1_1].into(),
            features: Default::default(),
        };

        let request: HttpRequest<Vec<u8>> = Request::new("app".to_owned(), "token".to_owned())
            .try_into_http_request(
                "https://homeserver.tld",
                SendAccessToken::IfRequired("auth_tok"),
                Cow::Owned(supported),
            )
            .unwrap();

        let (parts, body) = request.into_parts();

        assert_eq!(parts.method, Method::POST);
        assert_eq!(parts.headers[AUTHORIZATION], "Bearer auth_tok");
        assert_eq!(
            "https://homeserver.tld/_matrix/client/unstable/org.matrix.msc4174/pushers/ack",
            parts.uri
        );
        assert_eq!(
            json!({ "app_id": "app", "ack_token": "token" }),
            serde_json::from_slice::<JsonValue>(&body).unwrap()
        );

        let path_args: &[&str] = &[];
        let request = HttpRequest::from_parts(parts, body.as_slice());
        let request = Request::try_from_http_request(request, path_args).unwrap();

        assert_eq!(request.app_id, "app");
        assert_eq!(request.ack_token, "token");
    }

    #[test]
    fn ack_response_is_200_with_an_empty_object() {
        let response = Response::new().try_into_http_response::<Vec<u8>>().unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[CONTENT_TYPE], "application/json");
        assert_eq!(response.body(), b"{}");

        let (parts, body) = response.into_parts();
        let response = HttpResponse::from_parts(parts, body.as_slice());

        Response::try_from_http_response(response).unwrap();
    }
}
