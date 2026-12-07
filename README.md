![Laravel Rust ActiveCampaign](banners/laravel-rust-activecampaign.png)

# Laravel Rust ActiveCampaign

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-activecampaign?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-activecampaign/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-activecampaign/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-activecampaign/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-activecampaign?style=flat-square)](LICENSE.md)

[ActiveCampaign](https://www.activecampaign.com/) API v3 client for [Laravel for Rust](https://laravel.com/rust): contacts (incl. sync by email), lists and subscriptions, tags and contact tags, deals, pipelines, campaigns, automations, webhooks and users.

Rust port of [jeffersongoncalves/laravel-activecampaign](https://github.com/jeffersongoncalves/laravel-activecampaign).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-activecampaign = { git = "https://github.com/jeffersongoncalves/laravel-rust-activecampaign" }
```

```rust
providers.add(laravel_rust_activecampaign::ActiveCampaignServiceProvider);
```

| Env | Default | |
|---|---|---|
| `ACTIVECAMPAIGN_API_URL` | empty | `https://<account>.api-us1.com` (Settings → Developer) |
| `ACTIVECAMPAIGN_API_KEY` | empty | Sent as `Api-Token` |
| `ACTIVECAMPAIGN_DEFAULT_LIMIT` | `20` | Page size of list calls |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_activecampaign::ActiveCampaign;
use serde_json::json;

async fn signup(ac: Inject<ActiveCampaign>) -> laravel::Result<()> {
    let contact = ac.contacts().sync(json!({ "email": "ann@example.com", "firstName": "Ann" })).await?;
    let id = contact["contact"]["id"].as_str().unwrap_or_default();
    ac.lists().subscribe(3, id).await?;
    ac.tags().add_to_contact(12, id).await?;
    ac.automations().add_contact(7, id).await?;
    Ok(())
}
```

| Resource | Calls |
|---|---|
| `contacts()` | `list(filters)`, `get`, `create`, `update`, `delete`, `sync` |
| `lists()` | `list`, `get`, `create`, `delete`, `subscribe`, `unsubscribe` |
| `tags()` | `list`, `get`, `create(name, kind)`, `delete`, `add_to_contact`, `remove_from_contact(contact_tag_id)` |
| `deals()` | `list`, `get`, `create`, `update`, `delete` |
| `pipelines()`, `campaigns()` | `list`, `get` |
| `automations()` | `list`, `get`, `add_contact` |
| `webhooks()` | `list`, `get`, `create(name, url, events, sources)`, `delete` |
| `users()` | `me`, `list` |

List calls take filters as `&[("email", "ann@example.com".into()), ("limit", "50".into())]` (`limit` and `offset` default to the configured page size and 0). Ids take numbers or strings. Every call returns the API's JSON as `serde_json::Value`; `get/post/put/delete` reach any other endpoint.

## Errors

`Result<Value, ActiveCampaignError>`: `InvalidArgument` (missing `email`, `name`, `title`... nothing was sent), `Api { status, message, body }` with ActiveCampaign's `message` or first error title, `Http(..)`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
