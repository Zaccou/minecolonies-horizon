//! Les boucles natives du port — et ce qui n'est **pas** un module de ce crate.
//!
//! `hut_tick.rs` remplit le slot publié `block_entities.tick` : c'est le
//! **helper** de la ligne `[[native.loop]]` de `horizon-mod.toml`, pas un
//! sous-module. Le lanceur lit ce fichier et le compile dans le crate de patch
//! du jeu, à côté de la boucle, où il voit `BlockEntityTickSlot`,
//! `BlockEntityTick`, `LoopFlow` et `TickedKind` sans une seule ligne `use`
//! (`crates/horizon-mod-package/src/manifest/loops.rs:2-3` ;
//! `docs/modding/src/concepts/native-route/3-loops.md:52-53`).
//!
//! Le déclarer ici (`pub mod hut_tick;`) compilerait du code de jeu dans le
//! crate du mod, qui ne dépend que de `horizon-mod-api` : `cargo check`
//! échouerait sur des types absents, et le patch natif verrait deux `HutTick`.
//! Ce module existe donc pour que `pub mod loops;` (`src/lib.rs:452`) ait un
//! fichier, et laisse le helper au build natif.
//!
//! Ce que le slot ne peut pas encore faire est nommé dans `MANQUANT.md`, à
//! côté du helper.
