//! Le tick d'un block entity du port, tel que la boucle native le remet et le reprend.
//!
//! **Un passage, trois étapes.** Le slot du jeu (`src/loops/hut_tick.rs`) donne le **type**
//! du block entity visité, sa **position** et son **compound sauvé** ; ce module dit quelle
//! règle s'applique ([`rule_for`]), la fait tourner sur le compound ([`tick`]), et rend ce
//! qu'elle a fait ([`Outcome`]) pour que le slot marque le bloc modifié ou sache ce qui
//! manque.
//!
//! **Ce que le tick lit et réécrit est le compound, pas un état à part.** C'est le choix du
//! module (`mod.rs`, *Trois choix de portage*, point 1) : le compound du block entity est
//! ce que le jeu sauvegarde avec le chunk (`ModBlockEntity::nbt`,
//! `crates/horizon-mod-vocab/src/item/containers.rs:29-33`), donc une règle qui lit et
//! réécrit ces clés survit à un rechargement sans rien avoir à déclarer.
//!
//! **Deux règles aujourd'hui, et deux refus nommés.** Le tonneau ([`Rule::Barrel`],
//! `TileEntityBarrel.java:65-108`) est le tour complet : il lit `items`/`timer`/`done`,
//! avance son compteur sur un tick de travail, et réécrit les trois clés. La hutte
//! ([`Rule::Hut`], `TileEntityColonyBuilding.java:452-525`) **décide** ses travaux avec
//! [`BuildingEntity::steps`] et les rend comme [`Outcome::NeedsWorld`] : les quatre
//! demandent un fait du monde (la carte des claims, les panneaux, un schéma chargé) que la
//! boucle ne donne pas encore. `src/loops/MANQUANT.md` porte la surface exacte qui manque.
//!
//! **Pourquoi ces deux types et pas les quatorze de [`Kind`].** [`Kind`] est la table Java
//! (`TileEntityInitializer.java:15-47`) ; la boucle, elle, donne l'identifiant **enregistré**
//! du block entity, et un seul des quatorze en a un aujourd'hui (`src/lib.rs:151-161`
//! déclare `minecolonies:hut` sur `minecolonies:blockhutbuilder`). L'identifiant de la
//! hutte n'est même pas celui de sa classe Java (`minecolonies:colonybuilding`) : c'est le
//! type propre au port. Une règle pour un type non enregistré ne serait jamais visitée.

use mod_api::Compound;

use super::barrel::{self, Barrel};
use super::building::{BuildingEntity, Step};
use super::Kind;

/// La règle de tick d'un type de block entity du port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les deux types qui ont une règle, et aucun de plus
pub enum Rule {
    /// `minecolonies:barrel` : la fermentation du compost.
    Barrel,
    /// `minecolonies:hut` : la classe Java `TileEntityColonyBuilding`.
    Hut,
}

/// La règle du type enregistré `type_id`, ou `None` quand le port n'en a pas : le slot
/// laisse alors le block entity au jeu, sans rien lui écrire.
///
/// Rend `None` pour un type d'un autre namespace, et pour un identifiant de [`Kind`] —
/// `minecolonies:rack` par exemple — qu'aucun bloc du port ne peut porter aujourd'hui.
pub fn rule_for(type_id: &str) -> Option<Rule> {
    if type_id == crate::hut::TYPE_ID {
        return Some(Rule::Hut);
    }
    if type_id == barrel::TYPE_ID {
        return Some(Rule::Barrel);
    }
    None
}

/// Le tirage du tick de travail que le port prend faute du `RandomSource` du niveau : la
/// moyenne de Java (`TileEntityBarrel.java:54`), d'où **deux jours de jeu** exactement,
/// `TIMER_END / AVERAGE_TICKS` passages (`:101`). Java tire `1 + random(40)` à chaque
/// passage (`:69`) ; la boucle ne reçoit pas le hasard du niveau, et `src/loops/MANQUANT.md`
/// nomme la surface qui manque. Même durée, cadence régulière au lieu d'irrégulière.
pub const DEFAULT_DRAW: u32 = barrel::AVERAGE_TICKS as u32;

/// L'état que le bloc doit reprendre après un tick : une propriété et sa valeur, que
/// l'appelant résout contre le registre (Java `updateBlock`, `TileEntityBarrel.java:106`,
/// `:288-291`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resync {
    /// Le bloc à remettre en accord avec l'état sauvé.
    pub at: [i32; 3],
    /// La propriété d'état à poser (`variant`).
    pub property: &'static str,
    /// Sa valeur (`done`).
    pub value: &'static str,
}

/// Ce qu'un tick a fait de l'état sauvé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : trois issues, aucune autre
pub enum Outcome {
    /// Rien n'était dû ce tick : le compound n'a pas été touché.
    Idle,
    /// L'état sauvé a changé. `resync` est le bloc que l'appelant doit remettre en accord
    /// avec l'état (`updateBlock`, `TileEntityBarrel.java:106`) : c'est à lui de résoudre
    /// la propriété et de l'écrire.
    Wrote { resync: Option<Resync> },
    /// Le tick de cette classe demande un fait du monde que la boucle ne donne pas :
    /// `step` est le travail que le port a décidé (`BuildingEntity::steps`), et il reste à
    /// faire dehors.
    NeedsWorld { kind: Kind, step: Step },
}

/// Un tick du block entity que `rule` gouverne, à `at`, sur son compound sauvé `saved`.
///
/// `game_time` est celui du niveau (`Level.getGameTime` : `i64`, une valeur négative se lit
/// comme zéro) et `draw` le tirage du tick de travail — [`DEFAULT_DRAW`] quand l'appelant
/// n'a pas le hasard du niveau.
pub fn tick(rule: Rule, at: [i32; 3], saved: &mut Compound, game_time: i64, draw: u32) -> Outcome {
    let time = u64::try_from(game_time).unwrap_or(0);
    match rule {
        Rule::Barrel => barrel_tick(at, saved, time, draw),
        Rule::Hut => hut_tick(saved, time),
    }
}

/// `TileEntityBarrel.tick` (`:65-73`), puis `updateTick` (`:83-107`) : un passage de
/// fermentation, et la réécriture des trois clés sauvées quand le compteur a bougé.
///
/// Un tonneau qui n'est pas plein ne fait rien de son passage (`:85`) : son compound garde
/// alors ses octets, pas une réécriture identique.
fn barrel_tick(at: [i32; 3], saved: &mut Compound, game_time: u64, draw: u32) -> Outcome {
    if !Barrel::sample_due(game_time, draw) {
        return Outcome::Idle;
    }
    let mut barrel = Barrel::from_compound(saved);
    let before = barrel;
    let finished = barrel.advance_sample();
    if barrel == before {
        return Outcome::Idle;
    }
    write_back(saved, &barrel);
    Outcome::Wrote {
        resync: finished.then_some(Resync {
            at,
            property: "variant",
            value: "done",
        }),
    }
}

/// `TileEntityColonyBuilding.tick` (`:452-525`) : le port **décide** les travaux dus, et
/// les refuse tous nommément aujourd'hui.
///
/// Les deux faits que le compound seul donne : rien ne charge de schéma en asynchrone dans
/// ce port (donc pas de travail `ApplyBlueprint`), et aucun objet colonie n'est gardé en
/// mémoire — `crate::wiring` relit l'enregistrement à chaque fois, donc la colonie d'un
/// lien est « déjà résolue » au sens de Java (`:508-511`).
fn hut_tick(saved: &Compound, game_time: u64) -> Outcome {
    let building = BuildingEntity::from_compound(saved);
    let steps = building.steps(game_time, false, true);
    match steps.first() {
        Some(step) => Outcome::NeedsWorld {
            kind: Kind::Building,
            step: *step,
        },
        None => Outcome::Idle,
    }
}

/// Réécrit les clés que la règle tient, et **elles seules** : `saveAdditional`
/// (`:205-211`) écrit `items`, `timer` et `done`, le reste du compound n'est pas au
/// tonneau. Une clé dont la valeur ne change pas n'est pas réinsérée ; le document du
/// block entity est donc préservé, et un tick ne peut pas effacer `gravedata` ou `style`
/// posés par une autre règle du port.
fn write_back(saved: &mut Compound, barrel: &Barrel) {
    let keys = barrel.merge();
    for (key, tag) in &keys {
        if saved.get(key) != Some(tag) {
            saved.insert(key.clone(), tag.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hut;
    use crate::tile_entities::barrel::{KEY_DONE, KEY_ITEMS, KEY_TIMER, MAX_ITEMS, TIMER_STEPS};
    use crate::tile_entities::nbt;
    use mod_api::Tag;

    const POS: [i32; 3] = [12, 64, -7];
    /// Une clé qu'aucune règle de tick ne tient : elle doit survivre à un passage.
    const FOREIGN: &str = "style";

    /// Un tonneau plein, tel que le jeu le tient : trois clés de la classe, plus une clé
    /// du port que le tick ne doit pas toucher.
    fn full_barrel() -> Compound {
        Compound::from([
            (KEY_ITEMS.into(), Tag::Int(MAX_ITEMS)),
            (KEY_TIMER.into(), Tag::Int(0)),
            (KEY_DONE.into(), nbt::boolean_tag(false)),
            (FOREIGN.into(), Tag::String(hut::STYLE_DEFAULT.into())),
        ])
    }

    #[test]
    fn le_tick_du_tonneau_lit_et_reecrit_le_compound() {
        let mut saved = full_barrel();

        // Rien avant le tick de travail : le tirage est une division du temps de jeu.
        assert_eq!(
            tick(Rule::Barrel, POS, &mut saved, 19, DEFAULT_DRAW),
            Outcome::Idle
        );
        assert_eq!(Barrel::from_compound(&saved).timer(), 0, "rien n'a bougé");

        assert_eq!(
            tick(Rule::Barrel, POS, &mut saved, 20, DEFAULT_DRAW),
            Outcome::Wrote { resync: None }
        );
        // L'état **sauvé** a bougé : c'est ce compound que le jeu écrira avec le chunk.
        assert_eq!(nbt::int(&saved, KEY_TIMER), Some(1));
        assert_eq!(nbt::int(&saved, KEY_ITEMS), Some(MAX_ITEMS));
        // Et le reste du document est intact.
        assert_eq!(
            nbt::text(&saved, FOREIGN).as_deref(),
            Some(hut::STYLE_DEFAULT)
        );
        assert_eq!(saved.len(), 4, "trois clés du tonneau et la clé étrangère");
    }

    #[test]
    fn le_tick_du_tonneau_mene_la_fermentation_au_bout() {
        let mut saved = full_barrel();
        let mut worked = 0;
        let mut resynced = Vec::new();
        // Un passage tous les `DEFAULT_DRAW` ticks de jeu ; le mûrissement en demande
        // `TIMER_STEPS` (`TileEntityBarrel.java:101`).
        let last = TIMER_STEPS as i64 * i64::from(DEFAULT_DRAW);
        for time in 1..=last {
            if let Outcome::Wrote { resync } =
                tick(Rule::Barrel, POS, &mut saved, time, DEFAULT_DRAW)
            {
                worked += 1;
                if let Some(resync) = resync {
                    resynced.push((time, resync));
                }
            }
        }
        assert_eq!(worked, TIMER_STEPS, "un passage de travail par étape");
        assert_eq!(resynced.len(), 1, "une seule resynchronisation");
        let (at_tick, resync) = resynced[0];
        assert_eq!(at_tick, last, "au tick où `done` passe à vrai");
        assert_eq!(
            resync,
            Resync {
                at: POS,
                property: "variant",
                value: "done",
            }
        );
        // Les trois clés, relues dans le compound et non dans l'objet qui vient d'écrire.
        assert_eq!(nbt::int(&saved, KEY_ITEMS), Some(0));
        assert_eq!(nbt::int(&saved, KEY_TIMER), Some(0));
        assert_eq!(nbt::boolean(&saved, KEY_DONE), Some(true));
        assert!(Barrel::from_compound(&saved).is_done());
    }

    #[test]
    fn un_tonneau_pas_plein_ne_reecrit_rien_au_tick() {
        let mut saved = Compound::from([(KEY_ITEMS.into(), Tag::Int(63))]);
        assert_eq!(
            tick(Rule::Barrel, POS, &mut saved, 20, DEFAULT_DRAW),
            Outcome::Idle
        );
        assert_eq!(saved.len(), 1, "aucune clé n'a été ajoutée");
        assert_eq!(nbt::int(&saved, KEY_TIMER), None, "le compteur n'a pas été écrit");
    }

    #[test]
    fn la_table_des_regles_du_tick_est_celle_des_types_enregistres() {
        assert_eq!(rule_for(barrel::TYPE_ID), Some(Rule::Barrel));
        assert_eq!(rule_for(hut::TYPE_ID), Some(Rule::Hut));
        // La table Java (`Kind`) et celle des règles se recouvrent **par le tonneau** : son
        // identifiant Java (`TileEntityInitializer.java:21`) est celui sous lequel un mod
        // l'enregistrerait. Les treize autres n'ont aucune règle, et aucun de leurs blocs ne
        // porte de type dans ce port (`src/lib.rs:151-161`).
        for kind in Kind::ALL {
            let expected = (kind == Kind::Barrel).then_some(Rule::Barrel);
            assert_eq!(rule_for(kind.type_id()), expected, "{kind:?}");
        }
        // La hutte, elle, n'a pas d'identifiant dans la table Java : le port a le sien.
        assert_eq!(Kind::from_type_id(hut::TYPE_ID), None);
        assert_eq!(rule_for("other:barrel"), None);
        assert_eq!(rule_for("minecolonies:blockhutbuilder"), None, "un bloc, pas un type");
    }

    #[test]
    fn le_tick_de_la_hutte_decide_et_refuse_nommement() {
        // Une hutte posée ne connaît aucune colonie : Java l'adopte (`:460-466`), ce qui
        // demande la carte des claims — un fait que la boucle ne donne pas.
        let mut placed = hut::initial_data();
        assert_eq!(
            tick(Rule::Hut, POS, &mut placed, 0, DEFAULT_DRAW),
            Outcome::NeedsWorld {
                kind: Kind::Building,
                step: Step::AdoptColony
            }
        );
        assert_eq!(placed, hut::initial_data(), "un refus n'écrit rien");

        // Une hutte liée rafraîchit ses panneaux une fois par seconde (`:470`), et rien
        // aux autres ticks.
        let mut linked = hut::initial_data();
        linked.extend(hut::with_colony(7, [10, 64, -10]));
        let before = linked.clone();
        assert_eq!(
            tick(Rule::Hut, POS, &mut linked, 20, DEFAULT_DRAW),
            Outcome::NeedsWorld {
                kind: Kind::Building,
                step: Step::RefreshSigns
            }
        );
        assert_eq!(
            tick(Rule::Hut, POS, &mut linked, 19, DEFAULT_DRAW),
            Outcome::Idle
        );
        assert_eq!(linked, before, "un refus ne touche pas le compound");
    }
}
