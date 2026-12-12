//! `PUT /_matrix/client/*/profile/{userId}`
//!
//! Replace the entire profile of a user.

pub mod v3 {
    //! `/v3/` ([MSC], not yet documented in spec)
    //!
    //! [MSC]: https://github.com/matrix-org/matrix-spec-proposals/pull/4437

    use ruma_common::{
        OwnedUserId,
        api::{auth_scheme::AccessToken, request, response},
        metadata,
        profile::UserProfile,
    };

    metadata! {
        method: PUT,
        rate_limited: true,
        authentication: AccessToken,
        history: {
            unstable("com.beeper.msc4437") => "/_matrix/client/unstable/com.beeper.msc4437/profile/{user_id}",
            stable("com.beeper.msc4437.stable") => "/_matrix/client/v3/profile/{user_id}",
        }
    }

    /// Request type for the `replace_profile` endpoint.
    #[request]
    pub struct Request {
        /// The user whose profile will be replaced.
        #[ruma_api(path)]
        pub user_id: OwnedUserId,

        /// The new profile.
        ///
        /// Fields that are stored but absent here are deleted.
        #[ruma_api(body)]
        pub profile: UserProfile,
    }

    /// Response type for the `replace_profile` endpoint.
    #[response]
    #[derive(Default)]
    pub struct Response {}

    impl Request {
        /// Creates a new `Request` with the given user ID and profile.
        pub fn new(user_id: OwnedUserId, profile: UserProfile) -> Self {
            Self { user_id, profile }
        }
    }

    impl Response {
        /// Creates an empty `Response`.
        pub fn new() -> Self {
            Self {}
        }
    }
}
