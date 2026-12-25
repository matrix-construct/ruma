//! `GET /_matrix/federation/*/publicRooms`
//!
//! Get all the public rooms for the homeserver.

pub mod v1 {
    //! `/v1/` ([spec])
    //!
    //! [spec]: https://spec.matrix.org/v1.19/server-server-api/#get_matrixfederationv1publicrooms

    use js_int::UInt;
    use ruma_common::{
        api::{request, response},
        directory::{PublicRoomsChunk, RoomNetwork},
        metadata,
    };

    use crate::authentication::ServerSignatures;

    metadata! {
        method: GET,
        rate_limited: false,
        authentication: ServerSignatures,
        path: "/_matrix/federation/v1/publicRooms",
    }

    /// Request type for the `get_public_rooms` endpoint.
    #[request]
    #[derive(Default)]
    pub struct Request {
        /// Limit for the number of results to return.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ruma_api(query)]
        pub limit: Option<UInt>,

        /// Pagination token from a previous request.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(
            feature = "compat-empty-string-null",
            serde(default, deserialize_with = "ruma_common::serde::empty_string_as_none")
        )]
        #[ruma_api(query)]
        pub since: Option<String>,

        /// Network to fetch the public room lists from.
        #[serde(flatten, skip_serializing_if = "ruma_common::serde::is_default")]
        #[ruma_api(query)]
        pub room_network: RoomNetwork,
    }

    /// Response type for the `get_public_rooms` endpoint.
    #[response]
    #[derive(Default)]
    pub struct Response {
        /// A paginated chunk of public rooms.
        pub chunk: Vec<PublicRoomsChunk>,

        /// A pagination token for the response.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub next_batch: Option<String>,

        /// A pagination token that allows fetching previous results.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub prev_batch: Option<String>,

        /// An estimate on the total number of public rooms, if the server has an estimate.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub total_room_count_estimate: Option<UInt>,
    }

    impl Request {
        /// Creates an empty `Request`.
        pub fn new() -> Self {
            Default::default()
        }
    }

    impl Response {
        /// Creates an empty `Response`.
        pub fn new() -> Self {
            Default::default()
        }
    }

    #[cfg(all(test, feature = "server"))]
    mod tests {
        use ruma_common::{
            api::{IncomingRequestExt as _, OutgoingResponseExt as _, error::FromHttpRequestError},
            directory::RoomNetwork,
        };
        use serde_json::{Value as JsonValue, from_slice as from_json_slice, json};

        use super::{Request, Response};

        #[test]
        fn query_names_the_network() {
            let irc = RoomNetwork::ThirdParty("irc".to_owned());

            assert_eq!(network("").unwrap(), RoomNetwork::Matrix);
            assert_eq!(network("?include_all_networks=false").unwrap(), RoomNetwork::Matrix);
            assert_eq!(network("?include_all_networks=true").unwrap(), RoomNetwork::All);
            assert_eq!(network("?third_party_instance_id=irc").unwrap(), irc);

            network("?include_all_networks=true&third_party_instance_id=irc").unwrap_err();
        }

        fn network(query: &str) -> Result<RoomNetwork, FromHttpRequestError> {
            let request = http::Request::builder()
                .method(http::Method::GET)
                .uri(format!("https://matrix.org/_matrix/federation/v1/publicRooms{query}"))
                .body(b"" as &[u8])
                .unwrap();

            Request::try_from_http_request(request, &[] as &[&str])
                .map(|request| request.room_network)
        }

        #[test]
        fn response_without_other_pages_omits_the_tokens() {
            let response = Response::new().try_into_http_response::<Vec<u8>>().unwrap();
            let body: JsonValue = from_json_slice(response.body()).unwrap();

            assert_eq!(body, json!({ "chunk": [] }));
        }
    }
}
