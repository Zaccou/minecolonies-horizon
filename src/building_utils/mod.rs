//! Les utilitaires des bâtiments : le sac d'items qu'un builder emporte au
//! chantier, et l'état d'une ressource de build.
//!
//! Java : `core/colony/buildings/utils/` — **3 fichiers, 316 lignes** (le brief
//! en annonce 317 ; `wc -l` en compte 316, l'écart est d'une ligne et ne change
//! aucune règle) : `BuilderBucket` (71), `BuildingBuilderResource` (241),
//! `package-info` (4, de la documentation de paquet, rien à porter).
//!
//! # Ce que la mission décrivait, et ce que ces fichiers contiennent
//!
//! Le brief parle de « calcul d'un emplacement, orientation d'une pièce,
//! conversion d'une position de bloc en position de bâtiment ». **Aucun des trois
//! n'est dans ce dossier**, et c'est vérifié plutôt que supposé :
//!
//! | Ce que le brief décrit | Où c'est vraiment | État dans le port |
//! | --- | --- | --- |
//! | orientation d'une pièce | `core/util/BuildingUtils.getRotationFromBlueprint` (`:124-179`), `.getRotationFromBlock` (`:181-199`) | `crate::util::building` |
//! | position de bloc → bâtiment | `core/util/BuildingUtils.commonBuildingFromPosition` (`:201-209`) | `crate::util::building` |
//! | calcul d'un emplacement | `core/colony/buildings/modules/BuildingResourcesModule.addNeededResource` (`:220-245`) : combien de cases un montant occupe | [`bucket::stacks_for`], et le reste au consommateur |
//!
//! Ce dossier, lui, porte deux objets partagés — un sac et une ligne de stock —
//! et c'est ce que ce module porte. Les trois autres règles sont déjà écrites
//! ailleurs et **ne sont pas recopiées ici**.
//!
//! | Fichier | La question à laquelle il répond |
//! | --- | --- |
//! | [`bucket`] | ce qu'un builder emporte, et combien de cases ça prend |
//! | [`resource`] | une ressource du build : ce qu'il en faut, ce qu'on en a, ce qui arrive |
//!
//! # Le doublon qui existait, et ce qui en reste
//!
//! [`resource::Availability`] est la même règle que `ui_window_06::resources` —
//! cette fenêtre a porté l'énumération **avant** ce module, et `ui_window_11` la
//! réexporte déjà (`ui_window_11/builder.rs:75`). Elle n'en déclare plus de copie :
//! `ui_window_06/resources.rs` réexporte celle d'ici, et n'y ajoute que son rang
//! de tri (`ui_window_06::resources::Availability::rank`, l'ordre de
//! `WindowResourceList.java:131`), à ne pas confondre avec
//! [`resource::Availability::declaration_rank`], l'`ordinal()` de Java. La place
//! de cette règle est ici : Java la déclare dans `BuildingBuilderResource`
//! (`:194-201`) et **deux fenêtres l'importent** (`WindowResourceList.java:20`,
//! `WarehouseOptionsModuleWindow.java:14`).
//!
//! La cascade, elle, reste écrite des deux côtés
//! ([`resource::BuilderResource::availability`] et `ui_window_06::resources::status`) :
//! `tests::le_port_et_la_fenetre_disent_la_meme_chose` les compare implémentation
//! par implémentation, donc une divergence casse un test au lieu de dormir.
//! `MANQUANT.md` §0 dit ce qu'il reste à faire.
//!
//! # Ce qui n'est pas ici, exprès
//!
//! - **le remplissage des sacs** (`BuildingResourcesModule.addNeededResource`,
//!   `:199-245`) : c'est la méthode du module de ressources d'un bâtiment, pas de
//!   l'utilitaire. Ce module fournit [`bucket::stacks_for`], la seule arithmétique
//!   qu'elle demande, et [`bucket::Bucket::set_total_stacks`], le champ qu'elle
//!   écrit.
//! - **la comparaison à l'item près** (`ItemStorage.equals` compare aussi les
//!   dégâts et le NBT, `api/crafting/ItemStorage.java:255-269`) : l'identité d'item
//!   du port est un [`ItemName`](crate::inventory::ItemName), sans composant.
//!   Voir `MANQUANT.md`.
//!
//! Rien ici ne lit d'horloge, de disque ni de réseau : ce sont des règles pures,
//! comme `crate::building` et `crate::placement` à côté.

pub mod bucket;
pub mod resource;

pub use bucket::{Bucket, stacks_for};
pub use resource::{Availability, BuilderResource, ResourceOrder};

/// D'où viennent les règles de ce module, en une ligne qu'un journal peut écrire.
pub const SOURCE: &str = "core/colony/buildings/utils/BuilderBucket.java (71 lignes) · \
core/colony/buildings/utils/BuildingBuilderResource.java (241 lignes)";

/// Pourquoi ce module a refusé de faire le calcul, nommé.
///
/// Un variant **n'est pas** une clé `lang` : celles-ci vivent dans
/// `assets/minecolonies/lang/`, que ce module ne possède pas, et aucun de ces trois
/// refus n'atteint un joueur — ils arrêtent un calcul, pas une action de jeu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the refusal set is this port's own and closed on purpose
pub enum Refusal {
    /// Un montant ou une taille de pile qui n'est pas un compte de jeu.
    ///
    /// Java ne refuse rien ici : `Math.ceil((double) amount / maxStackSize)`
    /// (`BuildingResourcesModule.java:222`) rend `Infinity` pour `maxStackSize == 0`
    /// et un cast `(int)` de `Infinity` vaut `Integer.MAX_VALUE` — un sac de deux
    /// milliards de cases, sans erreur. Le port nomme le cas.
    NotAQuantity {
        /// Le montant tel qu'il a été reçu, ou `0` pour une taille de pile.
        value: i32,
        /// `"amount"` ou `"max_stack_size"`.
        what: &'static str,
    },
    /// Un état que l'ordre du tri ne classe pas.
    ///
    /// Java lève une `NullPointerException` : `order.get(status)` rend `null` et
    /// `.compareTo(...)` est appelé dessus
    /// (`BuildingBuilderResource.java:236`). Un tri qui plante au milieu d'une
    /// liste laisse la liste à moitié triée ; le port refuse avant de trier.
    StatusNotRanked { status: &'static str },
}

impl Refusal {
    /// Un nom stable pour un journal ou un test, préfixé par le module.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NotAQuantity { .. } => "building_utils.refusal.not_a_quantity",
            Self::StatusNotRanked { .. } => "building_utils.refusal.status_not_ranked",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::ItemName;
    use crate::ui_window_06::resources::{
        Availability as WindowAvailability, ORDER as WINDOW_ORDER, status as window_status,
    };

    /// La correspondance entre les deux énumérations, écrite en `match` exhaustif :
    /// si Java gagne un sixième état et que le port l'ajoute d'un côté seulement,
    /// ce fichier ne compile plus.
    fn to_window(ours: Availability) -> WindowAvailability {
        match ours {
            Availability::NotNeeded => WindowAvailability::NotNeeded,
            Availability::InDelivery => WindowAvailability::InDelivery,
            Availability::DontHave => WindowAvailability::DontHave,
            Availability::NeedMore => WindowAvailability::NeedMore,
            Availability::HaveEnough => WindowAvailability::HaveEnough,
        }
    }

    fn from_window(inner: WindowAvailability) -> Availability {
        match inner {
            WindowAvailability::NotNeeded => Availability::NotNeeded,
            WindowAvailability::InDelivery => Availability::InDelivery,
            WindowAvailability::DontHave => Availability::DontHave,
            WindowAvailability::NeedMore => Availability::NeedMore,
            WindowAvailability::HaveEnough => Availability::HaveEnough,
        }
    }

    #[test]
    fn le_port_et_la_fenetre_declarent_les_cinq_etats_dans_le_meme_ordre() {
        // `BuildingBuilderResource.java:194-201`, l'ordre de l'énumération — celui
        // dont `Enum.ordinal()` dépend, et que le repli du comparateur utilise
        // (`:239`). C'est aussi la position dans `WINDOW_ORDER`, que Java passe au
        // constructeur du comparateur (`WindowResourceList.java:131`).
        let ours = [
            Availability::NotNeeded,
            Availability::InDelivery,
            Availability::DontHave,
            Availability::NeedMore,
            Availability::HaveEnough,
        ];
        for (rank, status) in ours.iter().enumerate() {
            assert_eq!(status.declaration_rank() as usize, rank);
            assert_eq!(to_window(*status).name(), status.name());
            let window_rank = WINDOW_ORDER
                .iter()
                .position(|other| *other == to_window(*status))
                .expect("la fenêtre classe les cinq états");
            assert_eq!(to_window(*status).rank() as usize, window_rank);
        }
    }

    #[test]
    fn le_port_et_la_fenetre_disent_la_meme_chose() {
        // La cascade de `BuildingBuilderResource.java:95-118`, sur les bornes qui
        // comptent : zéro, juste ce qu'il faut, un de moins, un de plus.
        let table = [
            (64, 64, 0, 0),
            (64, 63, 0, 0),
            (64, 63, 0, 1),
            (64, 63, 1, 0),
            (64, 63, 2, 0),
            (64, 0, 64, 0),
            (64, 0, 63, 0),
            (64, 0, 0, 3),
            (64, 0, 0, 0),
            (1, 0, 1, 0),
            (0, 0, 0, 0),
            (10, 100, 0, 0),
        ];
        for (amount, available, player, in_delivery) in table {
            let mut ours = BuilderResource::new(ItemName::new("minecraft:stone").expect("un identifiant valide"), amount);
            ours.set_available(available);
            ours.set_player(player);
            ours.set_in_delivery(in_delivery);
            assert_eq!(
                to_window(ours.availability()),
                window_status(amount, available, player, in_delivery),
                "amount={amount} available={available} player={player} delivery={in_delivery}"
            );
            assert_eq!(
                ours.missing_from_player(),
                crate::ui_window_06::resources::missing_from_player(player, available, amount)
            );
        }
    }

    #[test]
    fn l_ordre_de_la_fenetre_classe_le_plus_rare_en_premier_des_deux_cotes() {
        // `WindowResourceList.java:131` passe cet ordre-là, et
        // `BuildingBuilderResource.java:236` l'inverse : `DONT_HAVE` passe donc
        // devant `HAVE_ENOUGH`. Le port doit rendre le même tri depuis
        // `ResourceOrder`, sinon les deux listes s'affichent dans deux ordres.
        let order = ResourceOrder::new(&WINDOW_ORDER.map(from_window));
        assert_eq!(order.len(), 5);
        for left in WINDOW_ORDER {
            for right in WINDOW_ORDER {
                if left == right {
                    continue;
                }
                let a = with_status(from_window(left));
                let b = with_status(from_window(right));
                let ours = order.compare(&a, &b).expect("les cinq états sont classés");
                // Le rang de la fenêtre est déjà l'ordre voulu, et le comparateur
                // l'inverse (`:236`) : le plus grand rang passe devant.
                assert_eq!(ours, right.rank().cmp(&left.rank()));
            }
        }
    }

    /// Une ressource qui tombe dans l'état demandé, pour les cinq états.
    fn with_status(status: Availability) -> BuilderResource {
        let mut resource = BuilderResource::new(ItemName::new("minecraft:stone").expect("un identifiant valide"), 64);
        // (available, player, in_delivery) qui donnent l'état voulu, vérifiés par
        // le test de la cascade juste au-dessus.
        let (available, player, in_delivery) = match status {
            Availability::NotNeeded => (64, 0, 0),
            Availability::InDelivery => (0, 0, 1),
            Availability::DontHave => (0, 0, 0),
            Availability::NeedMore => (0, 1, 0),
            Availability::HaveEnough => (0, 64, 0),
        };
        resource.set_available(available);
        resource.set_player(player);
        resource.set_in_delivery(in_delivery);
        assert_eq!(resource.availability(), status);
        resource
    }

    #[test]
    fn chaque_variante_de_refus_porte_son_nom() {
        let all = [
            Refusal::NotAQuantity {
                value: 0,
                what: "max_stack_size",
            },
            Refusal::StatusNotRanked {
                status: Availability::DontHave.name(),
            },
        ];
        for refusal in all.iter() {
            assert!(refusal.name().starts_with("building_utils.refusal."));
            assert_eq!(refusal.to_string(), refusal.name());
        }
        assert_ne!(all[0].name(), all[1].name());
        // Le nom identifie la **variante**, pas la charge : deux refus de la même
        // famille se regroupent dans un journal, et ce sont les champs qui disent
        // lequel.
        assert_eq!(
            Refusal::NotAQuantity {
                value: -9,
                what: "amount"
            }
            .name(),
            all[0].name()
        );
    }

    #[test]
    fn le_module_nomme_ses_sources() {
        assert!(SOURCE.contains("BuilderBucket.java"));
        assert!(SOURCE.contains("BuildingBuilderResource.java"));
    }
}
