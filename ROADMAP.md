# Apotheosis Horizon — Roadmap Completo de Paridade

Este documento mapeia o que já está pronto na **Adventure Slice 1 (v0.1.1)** e tudo o que falta construir para atingir paridade completa com o **Apotheosis 9.2.0** na engine **Horizon (`api = "0.2"`, `050b304+`)**.

---

## Estado Atual (v0.1.1 — Corrigido e Validado)

- **Core (`crates/apotheosis-core`)**: 5 raridades (`Common`..`Mythic`), 5 World Tiers (`Haven`..`Pinnacle`), rolagem de afixos e sockets, 3 gemas (`Combatant`, `Guardian`, `Earth`), salvaging e simple reforging (até `Rare`), com testes unitários.
- **Blocos (3D)**: `salvaging_table` e `simple_reforging_table` com modelos 3D customizados, texturas 16×16 originais, `icon.png` 256×256 e receitas corrigidas (todas as 3 gemas viram `gem_dust`).
- **Combate / Loot / Comandos**: bônus de dano, defesa e mineração aplicados via hooks, drops de mobs escalados por World Tier (ferro → diamante → netherite em espadas, 4 peças de armadura e ferramentas) com RNG não-determinístico para mob farms, persistência de World Tier em `world_data_files`, comandos `/apotheosis`.

---

## Fase 1 — Adventure Completo (Slice 2: Estações, Gemas e Afixos Reais)

| Item | O que falta implementar | Hooks / Recursos Horizon |
| :--- | :--- | :--- |
| **Reforging Table (Tier 2)** | Bloco + menu + modelo 3D que desbloqueia reforja `Epic` e `Mythic` usando `arcane_sands` e `godforged_pearl` (hoje inutilizados para reforja). | `BlockEntityPart`, `MenuPart`, `data/<id>/horizon/block/` + `menu/` |
| **Gem Cutting Table** | Estação para fundir 2 gemas iguais + `gem_dust` + material de raridade e subir a raridade da gema (`Common` → `Mythic`). | `BlockEntityPart`, `MenuPart` |
| **Augmenting Table** | Permite rerrolar ou melhorar um único afixo específico usando `sigil_of_enhancement`. | `BlockEntityPart`, `MenuPart` |
| **Catálogo completo de Afixos** | Expandir de 3 stats simples para afixos reais: `Crit Chance`, `Crit Damage`, `Life Steal`, `Current HP Damage`, `Arrow Damage/Velocity`, `Armor Toughness`, `Max Health`, `Movement Speed`, `Reach`, `Prot Pierce`, efeitos on-hit/on-hurt e nomes prefixo+sufixo gerados no item. | `living_incoming_damage`, `living_damage_pre`, `player_break_speed`, `item_tooltip` + `minecraft:custom_name` |
| **Catálogo completo de Gemas** | Expandir de 3 gemas para o conjunto completo (ex.: `Core`, `Brawler`, `Tyrannical`, `Splendor`, `Royal`, `Warlord`, `Samurai`, `Endersurge`, etc.) com bônus específicos por classe de equipamento (arma, arco, armadura, ferramenta, escudo). | `apotheosis-core` + `data/<id>/horizon/item/` + texturas |
| **Sigils faltantes** | `Sigil of Socketing` (adiciona socket), `Sigil of Withdrawal` (remove gemas sem destruir), `Sigil of Enhancement` (melhora afixo), `Sigil of Malice` / `Supremacy`. | `CraftingRecipeKind` / `MenuPart` |
| **Arcos, Bestas, Escudos e Tridentes** | Suporte em `GearKind` e hooks de dano de projétil / bloqueio. | `GearKind`, `living_incoming_damage` |

---

## Fase 2 — Mundo, Bosses e Progressão de World Tiers (Slice 3)

| Item | O que falta implementar | Hooks / Recursos Horizon |
| :--- | :--- | :--- |
| **Apotheotic Bosses (Invaders)** | Spawn periódico de mobs Boss com equipamento affixado garantido, nome colorido por raridade, beam/partículas/som de anúncio no chat e drop garantido de item de raridade igual ou superior ao Boss. | `server_tick`, `level.spawn_entity`, `living_death` / `loot_drops` |
| **Rogue Spawners & Boss Dungeons** | Estruturas subterrâneas e torres de superfície com spawners modificados e baús de loot affixado. | `FeatureType` (`register_feature_type`) + `data/apotheosis/worldgen/feature/` & `placed_feature/` |
| **World Tier UI & Progressão Natural** | Tela customizada (`mod_screen_open` + keybind) para visualizar requisitos e alternar World Tier no jogo sem precisar de OP/comando, com desbloqueio por marcos (matar Boss, derrotar Wither/Ender Dragon, equipar conjunto Rare/Epic). | `host.mod_screen_open`, `screen_render_post`, `screen_mouse_button_pressed_pre`, `world_data_files` |
| **Loot Tables de Baús** | Injetar gemas, sigils e itens affixados em baús de dungeons, strongholds, bastions e end cities. | `loot_drops` (filtrando loot tables de baús além de entidades) |

---

## Fase 3 — Módulo Enchanting (Slice 4)

| Item | O que falta implementar |
| :--- | :--- |
| **Estantes customizadas** | `HellShelf`, `Blazing HellShelf`, `SeaShelf`, `Crystal SeaShelf`, `EndShelf`, `Pearl EndShelf`, `Draconic EndShelf`, `Heart-Forged SeaShelf`, `Melonshelf`, `Beeshelf`, `Sightshelf`, `Library of Alexandria` (armazenamento de encantamentos). |
| **Sistema Eterna / Quanta / Arcana** | Leitura dos blocos ao redor da Enchanting Table para calcular níveis acima de 30 (até 100), variância (`Quanta`), raridade/quantidade de encantamentos (`Arcana`) e clues. |
| **Encantamentos do Apotheosis** | `Capturing`, `Scavenger`, `Knowledge of the Ages`, `Life Mending`, `Berserker's Fury`, `Crescendo of Bolts`, `Endless Quiver`, `Boon of the Earth`, `Miner's Fervor`, `Chainsaw`, `Rebounding`, `Reflective Defenses`. |
| **Anvil Overhaul** | Remoção do limite "Too Expensive", combinação de livros acima do nível vanilla, `Splitting` e `Obliteration` via bigorna caindo. |

---

## Fase 4 — Módulos Spawner, Potion e Garden (Slice 5)

| Módulo | O que falta implementar |
| :--- | :--- |
| **Spawner** | Minerar spawners com Silk Touch, modificar delay/count/range/ignore-players/no-AI/redstone usando itens específicos (ex.: relógio, açúcar, olho de aranha fermentado, comparator, nether star, dragon egg) clicando com botão direito no spawner. |
| **Potion** | Poções de resistência, haste, conhecimento, vitalidade, `Potion Charm` (ativável no inventário/curio, com opção indestrutível via encantamento). |
| **Garden** | Altura configurável de cactos, cana-de-açúcar e bambu + `Ender Lead` (capturar e mover mobs passivos). |

---

## Fase 5 — Polimento, UX e Validação Final

1. **GUI customizada com sprites (`own_background: true`)** para todas as mesas (ícones de silhueta nos slots vazios, barra de custo de XP/material/sigil em tempo real, preview de raridade/sockets).
2. **Modelos 3D com rotação direcional (`facing`)** para todas as estações e estantes de livros.
3. **Tradução `pt_br.json`** completa além de `en_us.json`.
4. **Suíte de testes automatizados**: unit tests no `apotheosis-core`, testes `FakeHost` no `apotheosis-mod`, e comandos `/apotheosis test ...` para verificação E2E in-game.
