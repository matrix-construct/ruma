use ruma_common::serde::from_raw_json_value;
use serde::{Deserialize, Serialize, de, ser::SerializeStruct};
use serde_json::value::RawValue as RawJsonValue;
use smallstr::SmallString;

#[cfg(feature = "unstable-msc4174")]
use super::WebPushPusherData;
use super::{DisplayName, Lang, ProfileTag, Pusher, PusherIds, PusherKind};

#[derive(Debug, Deserialize)]
struct PusherDeHelper {
    #[serde(flatten)]
    ids: PusherIds,
    app_display_name: DisplayName,
    device_display_name: DisplayName,
    profile_tag: Option<ProfileTag>,
    lang: Lang,
    #[cfg(feature = "unstable-msc4174")]
    #[serde(default, deserialize_with = "ruma_common::serde::default_on_error")]
    activated: Option<bool>,
}

impl<'de> Deserialize<'de> for Pusher {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        let json = Box::<RawJsonValue>::deserialize(deserializer)?;

        let PusherDeHelper {
            ids,
            app_display_name,
            device_display_name,
            profile_tag,
            lang,
            #[cfg(feature = "unstable-msc4174")]
            activated,
        } = from_raw_json_value(&json)?;

        let kind = from_raw_json_value(&json)?;

        Ok(Self {
            ids,
            kind,
            app_display_name,
            device_display_name,
            profile_tag,
            lang,
            #[cfg(feature = "unstable-msc4174")]
            activated,
        })
    }
}

impl Serialize for PusherKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let st = serializer.serialize_struct("PusherAction", 3)?;

        match self {
            PusherKind::Http(data) => kind_and_data(st, "http", data),
            PusherKind::Email(data) => kind_and_data(st, "email", data),
            #[cfg(feature = "unstable-msc4174")]
            PusherKind::WebPush(data) => kind_and_data(st, "webpush", data),
            #[cfg(feature = "unstable-msc4174")]
            PusherKind::UnstableWebPush(data) => {
                kind_and_data(st, "org.matrix.msc4174.webpush", data)
            }
            PusherKind::_Custom(custom) => kind_and_data(st, &custom.kind, &custom.data),
        }
    }
}

fn kind_and_data<S, T>(mut st: S, kind: &str, data: &T) -> Result<S::Ok, S::Error>
where
    S: SerializeStruct,
    T: Serialize,
{
    st.serialize_field("kind", kind)?;
    st.serialize_field("data", data)?;
    st.end()
}

#[derive(Debug, Deserialize)]
struct PusherKindDeHelper {
    kind: PushKind,
    data: Box<RawJsonValue>,
}

type PushKind = SmallString<[u8; 16]>;

impl<'de> Deserialize<'de> for PusherKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        let json = Box::<RawJsonValue>::deserialize(deserializer)?;
        let PusherKindDeHelper { kind, data } = from_raw_json_value(&json)?;

        match kind.as_ref() {
            "http" => from_raw_json_value(&data).map(Self::Http),
            "email" => from_raw_json_value(&data).map(Self::Email),
            #[cfg(feature = "unstable-msc4174")]
            "webpush" => web_push(&json, &data, Self::WebPush),
            #[cfg(feature = "unstable-msc4174")]
            "org.matrix.msc4174.webpush" => web_push(&json, &data, Self::UnstableWebPush),
            _ => from_raw_json_value(&json).map(Self::_Custom),
        }
    }
}

/// Parses the data of a Web Push pusher, or keeps the whole pusher as a custom kind.
///
/// The fallback keeps a stored pusher whose data does not fit readable, so that it can still be
/// listed and deleted.
#[cfg(feature = "unstable-msc4174")]
fn web_push<E>(
    json: &RawJsonValue,
    data: &RawJsonValue,
    kind: fn(WebPushPusherData) -> PusherKind,
) -> Result<PusherKind, E>
where
    E: de::Error,
{
    from_raw_json_value(data)
        .map(kind)
        .or_else(|_: E| from_raw_json_value(json).map(PusherKind::_Custom))
}

#[cfg(test)]
mod tests {
    use ruma_common::{
        canonical_json::assert_to_canonical_json_eq, push::HttpPusherData, serde::JsonObject,
    };
    use serde_json::{from_value as from_json_value, json};
    use strass::assert_let;

    use crate::push::{CustomPusherData, EmailPusherData, PusherKind};

    #[test]
    fn serialize_email() {
        // With default data fields.
        let mut data = EmailPusherData::new();
        let action = PusherKind::Email(data.clone());

        assert_to_canonical_json_eq!(
            action,
            json!({
                "kind": "email",
                "data": {},
            })
        );

        // With custom data fields.
        data.data.insert("custom_key".to_owned(), "value".into());
        let action = PusherKind::Email(data);

        assert_to_canonical_json_eq!(
            action,
            json!({
                "kind": "email",
                "data": {
                    "custom_key": "value",
                },
            })
        );
    }

    #[test]
    fn serialize_http() {
        // With default data fields.
        let mut data = HttpPusherData::new("http://localhost".to_owned());
        let action = PusherKind::Http(data.clone());

        assert_to_canonical_json_eq!(
            action,
            json!({
                "kind": "http",
                "data": {
                    "url": "http://localhost",
                },
            })
        );

        // With custom data fields.
        data.data.insert("custom_key".to_owned(), "value".into());
        let action = PusherKind::Http(data);

        assert_to_canonical_json_eq!(
            action,
            json!({
                "kind": "http",
                "data": {
                    "url": "http://localhost",
                    "custom_key": "value",
                },
            })
        );
    }

    #[test]
    fn serialize_custom() {
        let action = PusherKind::_Custom(CustomPusherData {
            kind: "my.custom.kind".to_owned(),
            data: JsonObject::new(),
        });

        assert_to_canonical_json_eq!(
            action,
            json!({
                "kind": "my.custom.kind",
                "data": {}
            })
        );
    }

    #[test]
    fn deserialize_email() {
        // With default data fields.
        let json = json!({
            "kind": "email",
            "data": {},
        });

        assert_let!(PusherKind::Email(data) = from_json_value(json).unwrap());
        assert!(data.data.is_empty());

        // With custom data fields.
        let json = json!({
            "kind": "email",
            "data": {
                "custom_key": "value",
            },
        });

        assert_let!(PusherKind::Email(data) = from_json_value(json).unwrap());
        assert_eq!(data.data.len(), 1);
        assert_eq!(data.data["custom_key"], "value");
    }

    #[test]
    fn deserialize_http() {
        // With default data fields.
        let json = json!({
            "kind": "http",
            "data": {
                "url": "http://localhost",
            },
        });

        assert_let!(PusherKind::Http(data) = from_json_value(json).unwrap());
        assert_eq!(data.url, "http://localhost");
        assert_eq!(data.format, None);
        assert!(data.data.is_empty());

        // With custom data fields.
        let json = json!({
            "kind": "http",
            "data": {
                "url": "http://localhost",
                "custom_key": "value",
            },
        });

        assert_let!(PusherKind::Http(data) = from_json_value(json).unwrap());
        assert_eq!(data.data.len(), 1);
        assert_eq!(data.data["custom_key"], "value");
    }

    #[test]
    fn deserialize_custom() {
        let json = json!({
            "kind": "my.custom.kind",
            "data": {}
        });

        assert_let!(PusherKind::_Custom(custom) = from_json_value(json).unwrap());
        assert_eq!(custom.kind, "my.custom.kind");
        assert!(custom.data.is_empty());
    }

    #[cfg(feature = "unstable-msc4174")]
    mod web_push {
        use ruma_common::{
            canonical_json::assert_to_canonical_json_eq,
            push::{HttpPusherData, PushFormat},
        };
        use serde_json::{
            Value as JsonValue, from_str as from_json_str, from_value as from_json_value, json,
            to_string as to_json_string,
        };
        use strass::assert_let;

        use crate::push::{Pusher, PusherKind, WebPushPusherData, set_pusher::v3::PusherPostData};

        const KINDS: [&str; 2] = ["webpush", "org.matrix.msc4174.webpush"];

        const BODY: &str = concat!(
            r#"{"kind":"NAME","data":{"url":"https://push.example/a?b=1","#,
            r#""auth":"BTBZMqHH6r4Tts7J_aSIgg","format":"event_id_only","#,
            r#""default_payload":{"aps":{"sound":"bing"}}}}"#,
        );

        #[test]
        fn kinds_round_trip_under_their_own_names() {
            for name in KINDS {
                let json = BODY.replace("NAME", name);
                let kind: PusherKind = from_json_str(&json).unwrap();
                let (("webpush", PusherKind::WebPush(data))
                | ("org.matrix.msc4174.webpush", PusherKind::UnstableWebPush(data))) =
                    (name, &kind)
                else {
                    panic!("{name} parsed as {kind:?}");
                };

                assert_eq!(data.url, "https://push.example/a?b=1");
                assert_eq!(data.auth, "BTBZMqHH6r4Tts7J_aSIgg");
                assert_eq!(data.format, Some(PushFormat::EventIdOnly));
                assert!(data.data.contains_key("default_payload"));
                assert_eq!(to_json_string(&kind).unwrap(), json);
            }
        }

        #[test]
        fn malformed_data_falls_back_to_custom() {
            for name in KINDS {
                let json = json!({
                    "kind": name,
                    "data": { "url": "https://push.example" },
                });

                let kind: PusherKind = from_json_value(json.clone()).unwrap();

                assert_let!(PusherKind::_Custom(_) = &kind);
                assert!(kind.web_push().is_none());
                assert_to_canonical_json_eq!(kind, json);
            }
        }

        #[test]
        fn activated_round_trips() {
            let pusher = |activated: Option<bool>| {
                let mut json = json!({
                    "pushkey": "abcdef",
                    "app_id": "my.matrix.app",
                    "kind": "org.matrix.msc4174.webpush",
                    "data": { "url": "https://push.example", "auth": "BTBZMqHH6r4Tts7J_aSIgg" },
                    "app_display_name": "My Matrix App",
                    "device_display_name": "My Phone",
                    "lang": "en",
                });

                if let Some(activated) = activated {
                    json["activated"] = JsonValue::Bool(activated);
                }

                json
            };

            for activated in [Some(true), Some(false), None] {
                let json = pusher(activated);
                let parsed: Pusher = from_json_value(json.clone()).unwrap();

                assert_eq!(parsed.activated, activated);
                assert_to_canonical_json_eq!(parsed, json);
            }

            let mut json = pusher(None);

            json["activated"] = json!("false");
            let parsed: PusherPostData = from_json_value(json).unwrap();

            assert_eq!(parsed.pusher.activated, None);
        }

        #[test]
        fn accessor_covers_both_kinds() {
            let data = || WebPushPusherData::new("https://push.example".to_owned(), "a".to_owned());
            let http = PusherKind::Http(HttpPusherData::new("https://push.example".to_owned()));

            assert!(PusherKind::WebPush(data()).web_push().is_some());
            assert!(PusherKind::UnstableWebPush(data()).web_push().is_some());
            assert!(http.web_push().is_none());
        }
    }
}
