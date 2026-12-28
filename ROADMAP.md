# Apotheosis Horizon — Status & Roadmap (v1.0.1)

Este documento resume o que já está implementado na **v1.0.1** (compilada contra Horizon `050b304`, `api = "0.2"`, WASM) e o que ainda pode ser expandido para paridade ainda mais profunda com o **Apotheosis 9.2.0** original.

---

## Estado Atual (v1.0.1)

- **Core (`crates/apotheosis-core`)**: 5 raridades (`Common`..`Mythic`), 5 World Tiers (`Haven`..`Pinnacle`), afixos, 7 gemas (`Combatant`, `Guardian`, `Earth`, `Brawler`, `Tyrannical`, `Vampiric`, `Marksman`), sigils, `is_natural_terrain_block`, cálculo de `Eterna`/`Quanta`/`Arcana`, encantamentos do Apotheosis, spawner modifiers, potion charms e testes unitários (`4/4`).
- **Adventure (5 estações)**: `Salvaging Table`, `Simple Reforging Table`, `Reforging Table (Tier 2)`, `Gem Cutting Table` e `Augmenting Table` com modelos 3D e menus.
- **Bosses, Worldgen & World Tiers**: Apotheotic Bosses (Invaders) com cooldown e anúncio, torres e dungeons (`BossTower`, `RogueDungeon`) com checagem segura de terreno natural e block entities (`is_area_natural` / `place_structure_checked`, evitando sobrescrever bases e baús), além de UI dedicada de World Tiers (`/apotheosis menu`).
- **Enchanting**: 8 estantes customizadas (`HellShelf`, `Blazing HellShelf`, `SeaShelf`, `Crystal SeaShelf`, `EndShelf`, `Draconic EndShelf`, `Melonshelf`, `Beeshelf`), `Library of Alexandria`, sistema `Eterna`/`Quanta`/`Arcana`, encantamentos customizados e anvil overhaul.
- **Spawner, Potion & Garden**: modificadores de spawner persistidos em `world_data_files`, 6 `Potion Charms`, altura estendida de plantas e `Ender Lead`.
- **Tradução & Licenciamento**: `en_us.json` e `pt_br.json` com paridade **50/50**, `LICENSE` + `NOTICE` limpos e **0** assets proprietários de `LICENSE_ASSETS`.

---

## Próximos Passos (Polimento & Paridade Profunda)

| Prioridade | Item | Detalhes |
| :--- | :--- | :--- |
| Média | **GUIs customizadas (`own_background: true`)** | Substituir o fundo genérico vanilla nas 5 mesas (`tables.rs`) e na `Library of Alexandria` (`enchanting.rs`) por layouts/sprites próprios com silhuetas nos slots vazios. |
| Média | **Testes `FakeHost` integrados ao CI** | Incluir/automatizar a execução de `mod/src/tests.rs` junto com `crates/apotheosis-core` (e cobrir `is_area_natural` / `place_structure_checked`). |
| Média | **Screenshots no catálogo oficial** | Capturar imagens in-game (mesas, torres, UI de World Tiers, estantes) e adicionar em `screenshots/apotheosis/` no `horizon-mods`. |
| Baixa | **Library of Alexandria completa** | Expandir a estação de 2 slots (`Imbue`) para um banco persistente de armazenamento/extração de encantamentos. |
| Baixa | **Worldgen nativo (`FeatureType`)** | Migrar a geração sob demanda em `tick_world_exploration` para features nativas de chunk (`register_feature_type`). |
| Baixa | **Assinatura minisign** | Assinar releases futuras do `.hmod` com chave pública minisign. |
