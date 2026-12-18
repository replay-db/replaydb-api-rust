# replaydb-api-rust

Rust-gRPC-Client für [replaydb](https://github.com/replay-db/replaydb) —
generiert aus [`proto/replaydb.proto`](proto/replaydb.proto).

## Installation

```toml
[dependencies]
replaydb-api = { git = "https://github.com/replay-db/replaydb-api-rust" }
tokio = { version = "1", features = ["full"] }
```

## Verwendung

```rust
use replaydb_api::replaydb::replay_db_client::ReplayDbClient;
use replaydb_api::replaydb::{AppendRequest, StreamAppend, NewEvent, ExpectedVersionKind};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = ReplayDbClient::connect("http://localhost:50051").await?;

    // Events an einen Stream anfügen
    let response = client
        .append(AppendRequest {
            appends: vec![StreamAppend {
                stream: "user-123".into(),
                expected_kind: ExpectedVersionKind::Any as i32,
                events: vec![NewEvent {
                    event_id: uuid::Uuid::new_v4().into_bytes().to_vec(),
                    event_type: "user.registered.v1".into(),
                    payload: br#"{"name":"Ada"}"#.to_vec(),
                    ..Default::default()
                }],
                ..Default::default()
            }],
        })
        .await?
        .into_inner();
    println!("committet bis global_seq {}", response.last_global_seq);
    Ok(())
}
```

## Umfang

Das Crate enthält den generierten `ReplayDbClient` (alle RPCs: Event-Store
mit Append/ReadStream/ReadAll, das bidirektionale Subscribe-Protokoll, Named
Subscriptions mit Checkpoints, WASM-Projektionen, Read-Model-Query,
Snapshots und Admin mit Backup/Restore) sowie die prost-Message-Typen im
Modul `replaydb_api::replaydb`.

## Regenerieren

Die Bindings entstehen zur **Build-Zeit** aus der Proto-Kopie (`build.rs`
mit protox + tonic-prost-build, kein protoc nötig) — dieses Repo enthält
daher keinen eingecheckten Generat-Code. Beim Release des Hauptrepos wird
bei geändertem `replaydb.proto` automatisch die Proto-Kopie aktualisiert
(Workflow `SDK-Sync` im [Hauptrepo](https://github.com/replay-db/replaydb));
der nächste `cargo build` generiert die Bindings neu. Die Generator-Logik
liegt zentral im Hauptrepo (`scripts/generate-sdks.sh`, Sprache `rust`).
Manuell aus einem Hauptrepo-Checkout:

```sh
bash scripts/generate-sdks.sh generate rust <pfad-zu-diesem-checkout>
cargo build   # erzeugt die Bindings neu
```

## Versionierung

Das Crate versioniert über das `version`-Feld in der Cargo.toml; der
SDK-Sync setzt es bei Semver-Releases auf die Release-Version und taggt das
Repo mit demselben Tag.
