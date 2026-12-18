//! Contrato do espelho de checks no GitHub (ticket #4, onda 2 da CI
//! externa) — ver `docs/ci-e-espelho-github.md`.
//!
//! Trava a equivalência entre o workflow canônico
//! (`.forgejo/workflows/ci.yml`) e o espelho
//! (`.github/workflows/ci.yml`): o espelho contém só os checks do job
//! `test`, na imagem hermética vinda do GHCR, com a guarda de
//! `server_url`, sem segredos e sem nenhum passo do job de CD
//! (build multiarch, R2 e Banca continuam exclusivos do canônico).

use std::fs;

fn canonico() -> String {
    fs::read_to_string(".forgejo/workflows/ci.yml").expect(".forgejo/workflows/ci.yml deve existir")
}

fn espelho() -> String {
    fs::read_to_string(".github/workflows/ci.yml")
        .expect(".github/workflows/ci.yml deve existir (espelho de checks do ticket #4)")
}

#[test]
fn espelho_usa_imagem_hermetica_do_ghcr() {
    let espelho = espelho();
    assert!(
        espelho.contains("ghcr.io/lumenpink/gost-ci-cross:latest"),
        "espelho deve usar a imagem gost-ci-cross do GHCR"
    );
    assert!(
        !espelho.contains("gambi.2lp.in/lumen/gost-ci-cross"),
        "espelho não deve apontar pro registro local da Gambi"
    );
}

#[test]
fn canonico_usa_imagem_hermetica_do_ghcr() {
    let canonico = canonico();
    assert!(
        canonico.contains("ghcr.io/lumenpink/gost-ci-cross:latest"),
        "workflow canônico deve ler a imagem gost-ci-cross do GHCR"
    );
    assert!(
        !canonico.contains("gambi.2lp.in/lumen/gost-ci-cross"),
        "workflow canônico não deve apontar pro registro local da Gambi"
    );
}

#[test]
fn espelho_tem_guarda_de_server_url() {
    assert!(
        espelho().contains("if: github.server_url == 'https://github.com'"),
        "job do espelho precisa da guarda contra o fallback da Forgejo"
    );
}

#[test]
fn espelho_registra_safe_directory_pro_git_do_conteiner() {
    assert!(
        espelho().contains("git config --global --add safe.directory \"$GITHUB_WORKSPACE\""),
        "job em contêiner precisa registrar o safe.directory após o checkout"
    );
}

#[test]
fn espelho_contem_so_os_checks_do_canonico() {
    let espelho = espelho();
    let canonico = canonico();
    for comando in [
        "cargo fmt -- --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test --verbose",
    ] {
        assert!(
            canonico.contains(comando),
            "workflow canônico deve conter o check: {comando}"
        );
        assert!(espelho.contains(comando), "espelho sem o check: {comando}");
    }
}

#[test]
fn espelho_nao_publica_nem_usa_segredos() {
    let espelho = espelho();
    for proibido in [
        "secrets.",
        "GAMBI_2LP_IN_TOKEN",
        "GIT_2LP_TOKEN",
        "credentials.toml",
        "cargo publish",
        "deploy-banca",
        "CLOUDFLARE",
        "wrangler",
        "banca.git",
    ] {
        assert!(
            !espelho.contains(proibido),
            "espelho não deve conter '{proibido}': CD/publish é exclusivo do canônico"
        );
    }
    assert!(
        canonico().contains("deploy-banca"),
        "o deploy continua no workflow canônico"
    );
}

#[test]
fn espelho_nao_traz_o_par_de_no_proxy_que_o_github_rejeita() {
    let espelho = espelho();
    assert!(
        !(espelho.contains("no_proxy") && espelho.contains("NO_PROXY")),
        "no_proxy e NO_PROXY juntos no mesmo env invalidam o workflow no GitHub"
    );
}
