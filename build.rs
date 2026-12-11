//! Embute no .exe o ícone do app e o pedido para abrir sempre como administrador, necessário
//! para os ajustes que valem para o PC inteiro.
//!
//! Só na versão final (`--release`): assim `cargo test` e `cargo run` comuns
//! continuam rodando sem o pedido de permissão do Windows.

use embed_manifest::manifest::ExecutionLevel;
use embed_manifest::{embed_manifest, new_manifest};

fn main() {
    let windows = std::env::var_os("CARGO_CFG_WINDOWS").is_some();
    let final_ = std::env::var("PROFILE").is_ok_and(|perfil| perfil == "release");
    if windows && final_ {
        embed_manifest(
            new_manifest("PosInstalacao").requested_execution_level(ExecutionLevel::RequireAdministrator),
        )
        .expect("não consegui embutir o manifesto de administrador");
    }
    if windows {
        // Ícone que o Explorador e a barra de tarefas mostram para o .exe.
        embed_resource::compile("assets/icone/icone.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("não consegui embutir o ícone");
    }
    println!("cargo:rerun-if-changed=assets/icone/icone.ico");
    println!("cargo:rerun-if-changed=build.rs");
}
