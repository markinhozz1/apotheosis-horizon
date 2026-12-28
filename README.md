# Apotheosis Horizon

Port em **Rust/WASM** do **Apotheosis 9.2.0** para o **Horizon (`api = "0.2"`, SDK `32847fd`)**.

Implementa os principais módulos do Apotheosis: Adventure (raridades, afixos, 7 gemas, estações de salvaging/reforging/gem cutting/augmenting, sigils), Bosses & World Tiers com UI dedicada, Worldgen (torres e dungeons), Enchanting (Eterna/Quanta/Arcana, estantes customizadas, Library of Alexandria, encantamentos e anvil overhaul), Spawner Modifiers, Potion Charms e Garden (`Ender Lead`).

## Estrutura

- `crates/apotheosis-core/` — lógica pura em Rust (raridades, afixos, gemas, world tiers, enchanting, serialização e testes unitários).
- `mod/` — pacote Horizon WASM (`horizon-mod.toml`, código `src/`, `assets/`, `data/`, `icon.png`).
- `scripts/` — geradores procedurais de texturas, modelos e receitas originais.

## Instalação

1. Baixe `apotheosis.hmod` na aba **Releases** e coloque em `%APPDATA%\horizon\horizon-mods\`.
2. Garanta `mod.apotheosis:true` em `%APPDATA%\horizon\horizon-mods.txt`.

## Comandos Principais

- `/apotheosis info` — resumo da versão e progresso de World Tier.
- `/apotheosis menu` — abre a interface de World Tiers.
- `/apotheosis tiers` / `/apotheosis progress` — lista tiers e requisitos.
- `/apotheosis enchant_stats` — exibe estatísticas de Eterna / Quanta / Arcana da mesa próxima.

## Testes

```bash
cargo test --workspace
```

## Licença & Créditos

Código sob licença [MIT](./mod/LICENSE). Projeto original: [Shadows-of-Fire/Apotheosis](https://github.com/Shadows-of-Fire/Apotheosis) (MIT).

Todos os assets (texturas, modelos, blockstates e ícone) são originais ou gerados proceduralmente por `scripts/`. Nenhum asset protegido por `LICENSE_ASSETS` do mod original está incluído — veja [mod/NOTICE](./mod/NOTICE).
