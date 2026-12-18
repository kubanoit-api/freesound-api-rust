# freesound-api

Rust client for the [Freesound APIv2](https://freesound.org/docs/api/): search, sounds, packs, users, analysis, previews.

## Install

```toml
[dependencies]
freesound-api = { git = "https://github.com/kubanoit-api/freesound-api-rust" }
```

Needs Tokio. Uses `reqwest` with `rustls`; no OpenSSL.

## Quick start

```rust
use freesound_api::{Client, Sort};

let client = Client::new(api_key)?;

let page = client.search()
    .query("piano")
    .filter("duration:[10 TO 30] loopable:true")
    .sort(Sort::DownloadsDesc)
    .fields(["id", "name", "duration", "previews"])
    .page_size(50)
    .send().await?;

for sound in &page.results {
    println!("{} {:?}", sound.name, sound.duration);
}
```

The API key comes from https://freesound.org/apiv2/apply. Methods that need OAuth2 (`me`, downloading originals and packs) take an access token instead: `Client::with_access_token(token)`.

### OAuth2

Freesound requires PKCE (S256) for the authorization code flow; the client generates the pair and builds the URL:

```rust
use freesound_api::{OAuth, Pkce};

let oauth = OAuth::new(client_id, client_secret)?;
let pkce = Pkce::generate()?;
println!("open: {}", oauth.authorization_url(&pkce, false));
let code = read_code_from_user();
let tokens = oauth.exchange_code(&code, &pkce).await?;
let client = Client::with_access_token(&tokens.access_token)?;

let tokens = oauth.refresh(tokens.refresh_token.as_deref().unwrap()).await?; // access tokens live 24h
```

Create the API credential with the redirect URL `https://freesound.org/home/app_permissions/permission_granted/`; Freesound then shows the code on screen. Codes are single-use and valid for 10 minutes.

## API

| Method | Resource |
| --- | --- |
| `client.search()` | `GET /search/` — builder: `query`, `filter`, `sort` / `sort_target`, `similar_to`, `similarity_space`, `group_by_pack`, `fields`, `page`, `page_size` |
| `client.sound(id)` | `GET /sounds/<id>/` — builder with `fields` |
| `client.sound_analysis(id)` | `GET /sounds/<id>/analysis/` |
| `client.similar_sounds(id)` | `GET /sounds/<id>/similar/` — `similarity_space`, `fields`, `page`, `page_size` |
| `client.sound_comments(id)` | `GET /sounds/<id>/comments/` — `page`, `page_size` |
| `client.user(name)` | `GET /users/<name>/` |
| `client.user_sounds(name)` | `GET /users/<name>/sounds/` |
| `client.user_packs(name)` | `GET /users/<name>/packs/` |
| `client.pack(id)` | `GET /packs/<id>/` |
| `client.pack_sounds(id)` | `GET /packs/<id>/sounds/` |
| `client.me()` | `GET /me/` — OAuth2 |
| `client.usage()` | `GET /usage/` |
| `client.download(url)` / `download_to(url, writer)` | fetch a preview or an original; the Authorization header is only sent to the API origin |
| `client.get_json(path, &query)` | any other resource as raw JSON |

### Models

`Sound` fields are all `Option`: the API only returns what `fields` asks for (default `id, name, tags, username, license`). Audio descriptors are flattened into `sound.descriptors` (`Descriptors`); `DESCRIPTOR_NAMES` lists the 61 names usable in `fields` and `filter`. `Analysis` adds similarity vectors `sim_laion_clap` and `sim_freesound_classic`.

Checked against live responses (2026-12): integer fields such as `samplerate`, `num_sounds` or `id` may arrive as floats or strings and are parsed leniently; `license` is a license URL; `sound.pack_name` and `user.home_page` exist but are missing from the docs; `usage` limits are strings like `"60/minute"`.

### Pagination

Lists return `Page<T>` (`count`, `next`, `previous`, `results`). `page.next_page(&client).await` follows `next` (same origin only) and returns `None` on the last page.

### Search filters

`filter` is passed through as-is in the Solr-like syntax of the API: `tag:guitar`, `duration:[10 TO 30]`, `type:(wav OR aiff)`, `pitch:[219.9 TO 220.1]`, `created:[NOW-1YEAR TO NOW]`. `SimilarTo::Sound(id)` or `SimilarTo::Vector(vec)` search by audio similarity.

### Errors and throttling

`Error::Api(ApiError { status, detail })` for non-2xx responses, `Error::Transport`, `Error::Decode`, `Error::InvalidUrl`, `Error::Io`. Helpers: `status()`, `is_unauthorized()`, `is_not_found()`, `is_rate_limited()`.

Freesound allows 60 requests per minute and 2000 per day for most resources; downloading originals, uploading, describing, commenting, rating and bookmarking are limited to 30 per minute and 500 per day. On 429 the client waits the duration named in the response (`Expected available in N seconds`) and retries up to 2 times; `Client::with_throttle_retries(n)` changes that.

## Terms

The Freesound API is free for non-commercial use only; credit Freesound and the sound authors according to each sound's license. See the [API terms of use](https://freesound.org/help/tos_api/).

## License

MIT
