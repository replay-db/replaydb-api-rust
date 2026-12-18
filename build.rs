//! Build-Skript: compiliert `proto/replaydb.proto` zu prost-Messages und
//! tonic-Client-Bindings.
//!
//! Wie im Hauptrepo (AGENTS.md, gRPC-Stack) wird der reine Rust-Compiler
//! `protox` statt protoc verwendet; ab tonic 0.14 liegt die prost-Codegen-
//! Integration in `tonic-prost-build`. Der generierte Code landet in
//! `OUT_DIR/replaydb.rs` und wird zur Build-Zeit neu erzeugt — dieses Repo
//! enthält daher keinen eingecheckten Generat-Code, nur die Proto-Kopie.
//! Generiert wird nur der Client (`build_server(false)`): Das SDK-Repo ist
//! die Client-Seite der API.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fds = protox::compile(["proto/replaydb.proto"], ["proto"])?;
    tonic_prost_build::configure()
        .build_client(true)
        .build_server(false)
        .compile_fds(fds)?;
    Ok(())
}
