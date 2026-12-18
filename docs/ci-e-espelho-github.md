# CI e espelho no GitHub

Contrato permanente de como a CI do tuitata se divide entre as
duas forjas. Parte da migração de CI externa (onda 2, ticket #4),
no desenho fechado da fábrica: checks fora de casa, publicação
em casa.

## Canônica

A forja canônica é a Gambi (`gambi.2lp.in/lumen/tuitata`):
tickets, PRs, ciclo cccp e releases nascem e fecham lá. O GitHub
(`github.com/lumenpink/tuitata`) é espelho público (vitrine) e
runner externo de checks, alimentado por push mirror da Gambi
(conferido sincronizado na main `050a82a` em 2026-12-18).

Issues e PRs vivem na Gambi; merge é ato exclusivo da forja.

## Workflows

- `.forgejo/workflows/ci.yml` — workflow canônico da Gambi, com
  dois jobs:
  - `test` — checks: `cargo fmt -- --check`,
    `cargo clippy --all-targets -- -D warnings` e
    `cargo test --verbose`, no contêiner `gost-ci-cross`.
  - `deploy-banca` — CD exclusivo de casa: build multiarch,
    upload dos pacotes pro Cloudflare R2 e rotação do manifesto
    na Banca, tudo com credencial interna da fábrica. Só roda
    em push pra main ou tag `v*`.
- `.github/workflows/ci.yml` — espelho de checks pro GitHub
  Actions. Contém **somente** os passos de verificação do job
  `test` do canônico, na mesma ordem e com os mesmos comandos,
  rodando no contêiner `ghcr.io/lumenpink/gost-ci-cross:latest`
  (a mesma imagem hermética, publicada no GHCR pela família
  gost-ci), sem segredos e sem nenhum passo de publicação. O
  job tem a guarda
  `if: github.server_url == 'https://github.com'`: se a Forgejo
  ler este arquivo pelo fallback, o job é pulado sem custo.
  Logo após o checkout, o passo
  `git config --global --add safe.directory "$GITHUB_WORKSPACE"`
  registra o workspace pro git do contêiner (sem isso ele
  recusa o diretório por *dubious ownership* nos passos que
  usam git).

A imagem dos dois jobs do workflow canônico também passa a ser
lida do GHCR (`ghcr.io/lumenpink/gost-ci-cross:latest`, mesma
tag `latest`): o host muda, a imagem é a mesma, e o publish
continua em casa.

O Actions do espelho precisa estar habilitado no GitHub (repo
criado por push mirror nasce com Actions desabilitado;
habilitado via API em 2026-12-18).

## Dependências

Todas as dependências são públicas, do crates.io (conferido no
`Cargo.lock`: única fonte é o índice do crates.io). O passo de
configuração do registro `lumen` que existe no job de CD do
canônico serve à publicação e fica em casa; o espelho de checks
não precisa de nenhuma configuração de registro nem de token.

O canônico não traz o par `no_proxy`/`NO_PROXY` em `env`, e o
espelho também não: no GitHub, as duas chaves juntas no mesmo
mapa `env` invalidam o workflow inteiro (o compilador de
workflows trata chaves de `env` sem distinguir caixa).

## Regra de sincronia

Quem muda os passos de verificação muda os dois arquivos no
mesmo ciclo, mantendo comandos e ordem idênticos. Os passos de
CD (`deploy-banca`: build multiarch, R2, Banca) existem só no
workflow canônico. O teste de contrato
`tests/github_workflow_test.rs` trava essa equivalência.
