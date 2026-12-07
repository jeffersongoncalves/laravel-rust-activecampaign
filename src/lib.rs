//! ActiveCampaign API v3 client for Laravel for Rust: contacts, lists, tags, deals, pipelines,
//! campaigns, automations, webhooks and users.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Value, json};

/// Package config, read from `ACTIVECAMPAIGN_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveCampaignConfig {
    /// Account URL, `https://<account>.api-us1.com`. `ACTIVECAMPAIGN_API_URL`.
    pub api_url: String,
    /// `ACTIVECAMPAIGN_API_KEY`, sent as `Api-Token`.
    pub api_key: String,
    /// Page size of list calls. `ACTIVECAMPAIGN_DEFAULT_LIMIT`, default 20.
    pub default_limit: u32,
}

impl Default for ActiveCampaignConfig {
    fn default() -> Self {
        Self {
            api_url: String::new(),
            api_key: String::new(),
            default_limit: 20,
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum ActiveCampaignError {
    /// A required argument is missing; nothing was sent.
    InvalidArgument(&'static str),
    /// ActiveCampaign refused the call: `message` (or the first error's `title`), the HTTP status
    /// and the whole JSON body.
    Api {
        status: u16,
        message: String,
        body: Value,
    },
    Http(client::Error),
}

impl fmt::Display for ActiveCampaignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument(message) => f.write_str(message),
            Self::Api { message, .. } => f.write_str(message),
            Self::Http(error) => write!(f, "ActiveCampaign request failed: {error}"),
        }
    }
}

impl std::error::Error for ActiveCampaignError {}

pub type Result<T> = std::result::Result<T, ActiveCampaignError>;

/// Query string pairs (filters, paging).
pub type Query<'a> = &'a [(&'a str, String)];

/// ActiveCampaign API v3 client.
#[derive(Debug, Clone, Default)]
pub struct ActiveCampaign {
    config: ActiveCampaignConfig,
}

#[allow(clippy::missing_errors_doc)]
impl ActiveCampaign {
    #[must_use]
    pub fn new(config: ActiveCampaignConfig) -> Self {
        Self { config }
    }

    fn http(&self) -> PendingRequest {
        PendingRequest::new()
            .base_url(format!(
                "{}/api/3",
                self.config.api_url.trim_end_matches('/')
            ))
            .accept_json()
            .header("Api-Token", &self.config.api_key)
    }

    async fn send(request: PendingRequest) -> Result<Value> {
        let response = request.send().await.map_err(ActiveCampaignError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            let status = response.status().as_u16();
            let message = body["message"]
                .as_str()
                .or_else(|| body["errors"][0]["title"].as_str())
                .map_or_else(
                    || format!("ActiveCampaign API error (HTTP {status})."),
                    str::to_owned,
                );
            return Err(ActiveCampaignError::Api {
                status,
                message,
                body,
            });
        }
        Ok(body)
    }

    pub async fn get(&self, path: &str, query: Query<'_>) -> Result<Value> {
        Self::send(self.http().get(path).query(query.to_vec())).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Result<Value> {
        Self::send(self.http().post(path).json(body)).await
    }

    pub async fn put(&self, path: &str, body: Value) -> Result<Value> {
        Self::send(self.http().put(path).json(body)).await
    }

    pub async fn delete(&self, path: &str) -> Result<Value> {
        Self::send(self.http().delete(path)).await
    }

    /// `limit` (default `default_limit`) + `offset` (default 0), then `filters`; a filter named
    /// `limit` or `offset` replaces the default.
    fn page<'a>(&self, filters: Query<'a>) -> Vec<(&'a str, String)> {
        let mut query = Vec::new();
        if !filters.iter().any(|(k, _)| *k == "limit") {
            query.push(("limit", self.config.default_limit.to_string()));
        }
        if !filters.iter().any(|(k, _)| *k == "offset") {
            query.push(("offset", "0".to_owned()));
        }
        query.extend(filters.iter().cloned());
        query
    }

    async fn list(&self, path: &str, filters: Query<'_>) -> Result<Value> {
        let query = self.page(filters);
        self.get(path, &query).await
    }

    #[must_use]
    pub const fn contacts(&self) -> Contacts<'_> {
        Contacts(self)
    }

    #[must_use]
    pub const fn lists(&self) -> Lists<'_> {
        Lists(self)
    }

    #[must_use]
    pub const fn tags(&self) -> Tags<'_> {
        Tags(self)
    }

    #[must_use]
    pub const fn deals(&self) -> Deals<'_> {
        Deals(self)
    }

    #[must_use]
    pub const fn pipelines(&self) -> Pipelines<'_> {
        Pipelines(self)
    }

    #[must_use]
    pub const fn campaigns(&self) -> Campaigns<'_> {
        Campaigns(self)
    }

    #[must_use]
    pub const fn automations(&self) -> Automations<'_> {
        Automations(self)
    }

    #[must_use]
    pub const fn webhooks(&self) -> Webhooks<'_> {
        Webhooks(self)
    }

    #[must_use]
    pub const fn users(&self) -> Users<'_> {
        Users(self)
    }
}

fn require(value: &Value, key: &str, message: &'static str) -> Result<()> {
    match &value[key] {
        Value::Null => Err(ActiveCampaignError::InvalidArgument(message)),
        Value::String(s) if s.is_empty() => Err(ActiveCampaignError::InvalidArgument(message)),
        _ => Ok(()),
    }
}

/// `/contacts`. Filters: `email`, `search`, `listid`, `status`, `limit`, `offset`.
pub struct Contacts<'a>(&'a ActiveCampaign);

#[allow(clippy::missing_errors_doc)]
impl Contacts<'_> {
    pub async fn list(&self, filters: Query<'_>) -> Result<Value> {
        self.0.list("/contacts", filters).await
    }

    pub async fn get(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.get(&format!("/contacts/{id}"), &[]).await
    }

    /// `attributes` needs `email`.
    pub async fn create(&self, attributes: Value) -> Result<Value> {
        require(&attributes, "email", "The \"email\" attribute is required.")?;
        self.0
            .post("/contacts", json!({ "contact": attributes }))
            .await
    }

    pub async fn update(&self, id: impl fmt::Display, attributes: Value) -> Result<Value> {
        self.0
            .put(&format!("/contacts/{id}"), json!({ "contact": attributes }))
            .await
    }

    pub async fn delete(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.delete(&format!("/contacts/{id}")).await
    }

    /// Create or update by `email`.
    pub async fn sync(&self, attributes: Value) -> Result<Value> {
        require(&attributes, "email", "The \"email\" attribute is required.")?;
        self.0
            .post("/contact/sync", json!({ "contact": attributes }))
            .await
    }
}

/// `/lists` and list subscriptions.
pub struct Lists<'a>(&'a ActiveCampaign);

#[allow(clippy::missing_errors_doc)]
impl Lists<'_> {
    pub async fn list(&self, filters: Query<'_>) -> Result<Value> {
        self.0.list("/lists", filters).await
    }

    pub async fn get(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.get(&format!("/lists/{id}"), &[]).await
    }

    /// `attributes` needs `name`.
    pub async fn create(&self, attributes: Value) -> Result<Value> {
        require(&attributes, "name", "The \"name\" attribute is required.")?;
        self.0.post("/lists", json!({ "list": attributes })).await
    }

    pub async fn delete(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.delete(&format!("/lists/{id}")).await
    }

    async fn status(
        &self,
        list: impl fmt::Display,
        contact: impl fmt::Display,
        status: u8,
    ) -> Result<Value> {
        self.0
            .post(
                "/contactLists",
                json!({ "contactList": { "list": list.to_string(), "contact": contact.to_string(), "status": status } }),
            )
            .await
    }

    pub async fn subscribe(
        &self,
        list: impl fmt::Display,
        contact: impl fmt::Display,
    ) -> Result<Value> {
        self.status(list, contact, 1).await
    }

    pub async fn unsubscribe(
        &self,
        list: impl fmt::Display,
        contact: impl fmt::Display,
    ) -> Result<Value> {
        self.status(list, contact, 2).await
    }
}

/// `/tags` and contact tags. Filters: `search`, `limit`, `offset`.
pub struct Tags<'a>(&'a ActiveCampaign);

#[allow(clippy::missing_errors_doc)]
impl Tags<'_> {
    pub async fn list(&self, filters: Query<'_>) -> Result<Value> {
        self.0.list("/tags", filters).await
    }

    pub async fn get(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.get(&format!("/tags/{id}"), &[]).await
    }

    /// `kind` is `contact` (the usual) or `template`.
    pub async fn create(&self, name: &str, kind: &str) -> Result<Value> {
        if name.is_empty() {
            return Err(ActiveCampaignError::InvalidArgument(
                "The tag \"name\" is required.",
            ));
        }
        self.0
            .post("/tags", json!({ "tag": { "tag": name, "tagType": kind } }))
            .await
    }

    pub async fn delete(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.delete(&format!("/tags/{id}")).await
    }

    pub async fn add_to_contact(
        &self,
        tag: impl fmt::Display,
        contact: impl fmt::Display,
    ) -> Result<Value> {
        self.0
            .post(
                "/contactTags",
                json!({ "contactTag": { "contact": contact.to_string(), "tag": tag.to_string() } }),
            )
            .await
    }

    /// Takes the contact-tag id (from `add_to_contact`), not the tag id.
    pub async fn remove_from_contact(&self, contact_tag: impl fmt::Display) -> Result<Value> {
        self.0.delete(&format!("/contactTags/{contact_tag}")).await
    }
}

/// `/deals`. Filters: `search`, `filters[stage]`, `filters[owner]`, `limit`, `offset`.
pub struct Deals<'a>(&'a ActiveCampaign);

#[allow(clippy::missing_errors_doc)]
impl Deals<'_> {
    pub async fn list(&self, filters: Query<'_>) -> Result<Value> {
        self.0.list("/deals", filters).await
    }

    pub async fn get(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.get(&format!("/deals/{id}"), &[]).await
    }

    /// `attributes` needs `title`.
    pub async fn create(&self, attributes: Value) -> Result<Value> {
        require(&attributes, "title", "The \"title\" attribute is required.")?;
        self.0.post("/deals", json!({ "deal": attributes })).await
    }

    pub async fn update(&self, id: impl fmt::Display, attributes: Value) -> Result<Value> {
        self.0
            .put(&format!("/deals/{id}"), json!({ "deal": attributes }))
            .await
    }

    pub async fn delete(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.delete(&format!("/deals/{id}")).await
    }
}

/// Deal pipelines (`/dealGroups`).
pub struct Pipelines<'a>(&'a ActiveCampaign);

#[allow(clippy::missing_errors_doc)]
impl Pipelines<'_> {
    pub async fn list(&self, filters: Query<'_>) -> Result<Value> {
        self.0.list("/dealGroups", filters).await
    }

    pub async fn get(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.get(&format!("/dealGroups/{id}"), &[]).await
    }
}

/// `/campaigns`.
pub struct Campaigns<'a>(&'a ActiveCampaign);

#[allow(clippy::missing_errors_doc)]
impl Campaigns<'_> {
    pub async fn list(&self, filters: Query<'_>) -> Result<Value> {
        self.0.list("/campaigns", filters).await
    }

    pub async fn get(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.get(&format!("/campaigns/{id}"), &[]).await
    }
}

/// `/automations`.
pub struct Automations<'a>(&'a ActiveCampaign);

#[allow(clippy::missing_errors_doc)]
impl Automations<'_> {
    pub async fn list(&self, filters: Query<'_>) -> Result<Value> {
        self.0.list("/automations", filters).await
    }

    pub async fn get(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.get(&format!("/automations/{id}"), &[]).await
    }

    pub async fn add_contact(
        &self,
        automation: impl fmt::Display,
        contact: impl fmt::Display,
    ) -> Result<Value> {
        self.0
            .post(
                "/contactAutomations",
                json!({ "contactAutomation": { "contact": contact.to_string(), "automation": automation.to_string() } }),
            )
            .await
    }
}

/// `/webhooks`.
pub struct Webhooks<'a>(&'a ActiveCampaign);

#[allow(clippy::missing_errors_doc)]
impl Webhooks<'_> {
    pub async fn list(&self, filters: Query<'_>) -> Result<Value> {
        self.0.list("/webhooks", filters).await
    }

    pub async fn get(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.get(&format!("/webhooks/{id}"), &[]).await
    }

    /// `events` defaults to `["subscribe"]`, `sources` to `["public", "admin", "api", "system"]`.
    pub async fn create(
        &self,
        name: &str,
        url: &str,
        events: Option<&[&str]>,
        sources: Option<&[&str]>,
    ) -> Result<Value> {
        if name.is_empty() {
            return Err(ActiveCampaignError::InvalidArgument(
                "The \"name\" attribute is required.",
            ));
        }
        if url.is_empty() {
            return Err(ActiveCampaignError::InvalidArgument(
                "The \"url\" attribute is required.",
            ));
        }
        let events = events.unwrap_or(&["subscribe"]);
        let sources = sources.unwrap_or(&["public", "admin", "api", "system"]);
        self.0
            .post(
                "/webhooks",
                json!({ "webhook": { "name": name, "url": url, "events": events, "sources": sources } }),
            )
            .await
    }

    pub async fn delete(&self, id: impl fmt::Display) -> Result<Value> {
        self.0.delete(&format!("/webhooks/{id}")).await
    }
}

/// `/users`.
pub struct Users<'a>(&'a ActiveCampaign);

#[allow(clippy::missing_errors_doc)]
impl Users<'_> {
    pub async fn me(&self) -> Result<Value> {
        self.0.get("/users/me", &[]).await
    }

    pub async fn list(&self) -> Result<Value> {
        self.0.get("/users", &[]).await
    }
}

/// Reads `ACTIVECAMPAIGN_*` and registers a shared [`ActiveCampaign`] (`Inject<ActiveCampaign>`).
pub struct ActiveCampaignServiceProvider;

impl ServiceProvider for ActiveCampaignServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = ActiveCampaignConfig::default();
        config.set(ActiveCampaignConfig {
            api_url: env.get("ACTIVECAMPAIGN_API_URL").unwrap_or_default(),
            api_key: env.get("ACTIVECAMPAIGN_API_KEY").unwrap_or_default(),
            default_limit: env
                .get("ACTIVECAMPAIGN_DEFAULT_LIMIT")
                .unwrap_or(defaults.default_limit),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<ActiveCampaignConfig>().clone();
        app.instance(ActiveCampaign::new(config));
    }
}
