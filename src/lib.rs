//! replaydb-api — Rust-gRPC-Client für replaydb, generiert aus
//! `proto/replaydb.proto`.
//!
//! Die Bindings werden zur Build-Zeit aus der Proto-Kopie erzeugt
//! (protox + tonic-prost-build, kein protoc nötig). Nach einem Update der
//! Proto-Kopie (SDK-Sync) genügt ein neues `cargo build`.

// Generierter Code: prost-Oneofs boxen ihre Varianten nicht — die
// Größendifferenz ist wire-formatbedingt und hier ausdrücklich erlaubt
// statt die Codegen-Ausgabe zu verfälschen.
#[allow(clippy::large_enum_variant)]
pub mod replaydb {
    include!(concat!(env!("OUT_DIR"), "/replaydb.rs"));
}

pub use replaydb::replay_db_client::ReplayDbClient;
