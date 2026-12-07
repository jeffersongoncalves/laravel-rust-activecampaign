use laravel::config::Env;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_rust_activecampaign::{ActiveCampaign, ActiveCampaignConfig, ActiveCampaignError};
use serde_json::{Value, json};

fn ac() -> ActiveCampaign {
    ActiveCampaign::new(ActiveCampaignConfig {
        api_url: "https://acme.api-us1.com/".into(),
        api_key: "key".into(),
        default_limit: 20,
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn contacts_lists_and_tags() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "contact": { "id": "1" } }));
            let ac = ac();
            ac.contacts()
                .list(&[("email", "a@b.c".into()), ("limit", "5".into())])
                .await?;
            ac.contacts()
                .sync(json!({ "email": "a@b.c", "firstName": "Ann" }))
                .await?;
            ac.lists().unsubscribe(3, "9").await?;
            ac.tags().add_to_contact(4, 9).await?;
            ac.webhooks()
                .create("hook", "https://x.test", None, None)
                .await?;

            let sent = http.sent();
            assert_eq!(
                sent[0].url(),
                "https://acme.api-us1.com/api/3/contacts?offset=0&email=a%40b.c&limit=5"
            );
            assert_eq!(sent[0].header("api-token"), Some("key"));
            assert_eq!(sent[1].url(), "https://acme.api-us1.com/api/3/contact/sync");
            assert_eq!(
                sent[1].json::<Value>().unwrap()["contact"]["firstName"],
                "Ann"
            );
            assert_eq!(
                sent[2].json::<Value>().unwrap(),
                json!({ "contactList": { "list": "3", "contact": "9", "status": 2 } })
            );
            assert_eq!(
                sent[3].json::<Value>().unwrap(),
                json!({ "contactTag": { "contact": "9", "tag": "4" } })
            );
            assert_eq!(
                sent[4].json::<Value>().unwrap()["webhook"]["sources"],
                json!(["public", "admin", "api", "system"])
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn errors() {
    app()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response()
                    .status(422)
                    .json(json!({ "errors": [{ "title": "Email address already exists in the system" }] })),
            );
            let ac = ac();
            assert!(matches!(
                ac.contacts().create(json!({ "firstName": "x" })).await,
                Err(ActiveCampaignError::InvalidArgument(_))
            ));
            assert!(matches!(
                ac.deals().create(json!({ "title": "" })).await,
                Err(ActiveCampaignError::InvalidArgument(_))
            ));
            match ac.contacts().create(json!({ "email": "a@b.c" })).await {
                Err(ActiveCampaignError::Api { status, message, .. }) => {
                    assert_eq!(status, 422);
                    assert_eq!(message, "Email address already exists in the system");
                }
                other => panic!("{other:?}"),
            }
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
