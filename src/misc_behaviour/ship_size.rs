//! La taille d'un navire pirate : les trois tailles, ce que chacune implique, et ce
//! qui refuse une taille inconnue.
//!
//! Java de référence : `core/colony/events/raid/pirateEvent/ShipSize.java`
//! (93 lignes) — l'énumération la plus petite de ce lot et celle qui décide le plus
//! de choses à la fois. Elle est lue à cinq endroits, qui sont la raison d'être de
//! chaque champ :
//!
//! | Ce que la taille décide | Où | Quel champ |
//! | --- | --- | --- |
//! | le nom du blueprint du navire | `AbstractShipRaidEvent.java:185`, `DrownedPirateRaidEvent.java:77`, `ShipBasedRaiderUtils.java:136-138` | `schematicPrefix` |
//! | la phrase du raid envoyée aux managers | `AbstractShipRaidEvent.java:216`, `DrownedPirateRaidEvent.java:113` | `messageID` |
//! | la composition d'une vague de débarquement | `AbstractShipRaidEvent.java:288-290` | `normal`, `archer`, `boss` |
//! | l'ordinal sauvegardé | `AbstractShipRaidEvent.java:519`, `:542` | l'énumération elle-même |
//! | **rien** | — | `raidLevel`, `spawnerCount` |
//!
//! **Deux champs sur six ne sont lus nulle part, et c'est mesuré.** `raidLevel` n'a
//! qu'une écriture (le constructeur, `:61`) : `grep -rn '\.raidLevel\b'` sur les
//! 4 377 fichiers Java ne rend que cette ligne. `spawnerCount` de même (`:40`, `:64`)
//! — le nombre de spawners d'un raid est `maxSpawners`, un champ distinct que
//! `addSpawner` incrémente (`AbstractShipRaidEvent.java:146`, `:553`). Les deux sont
//! portés quand même : ils font partie de l'énumération, un futur usage les lira, et
//! les taire serait écrire une énumération qui n'est pas celle du Java. Aucun code
//! du port ne les lit, et c'est dit ici plutôt que découvert plus tard.
//!
//! **Le seuil qui ressemble au champ n'est pas le champ.** La médiane de l'échelle
//! est `MEDIUM_HORDE_SIZE = 10` (`ColonyConstants.java:85`) et c'est la valeur du
//! champ `raidLevel` de `MEDIUM` — mais le **seuil** de l'échelle est `18`, une
//! constante privée à `ShipSize` (`:50`) qu'aucune autre classe ne connaît. Un raid
//! de 10 raiders (`= MEDIUM_HORDE_SIZE`) donne donc `MEDIUM` **parce que 10 < 18**,
//! pas parce que 10 est la constante. Les comparer ferait passer à `BIG` dès 10.
//!
//! **Le paramètre ment sur son contenu.** `getShipForRaiderAmount(int raidLevel)`
//! (`:76`) reçoit en réalité un **nombre de raiders** : les deux appelants lui
//! passent `amount` (`RaidManager.java:372`, `:385`, `:397` et `:369` →
//! `ShipBasedRaiderUtils.java:136`). L'échelle est donc en raiders, et le nom du
//! paramètre est une étiquette que le port garde en commentaire, pas en argument.
//!
//! **Ce qui refuse une taille inconnue : rien, et c'est le point.** Une taille
//! relue d'une sauvegarde est `ShipSize.values()[compound.getInt(TAG_SHIPSIZE)]`
//! (`:542`) : un ordinal hors bornes lève `ArrayIndexOutOfBoundsException`, il n'y a
//! ni refus nommé ni repli. Pire, un tag **absent** rend `0` (`CompoundTag.getInt`)
//! et donne `SMALL` sans un mot. Le port garde les deux comportements mais les
//! nomme : [`ShipSize::from_saved`] rend un [`Refusal`] au lieu de lancer, et le
//! `0` silencieux reste un `SMALL` — voir [`from_saved_ordinal`].
//!
//! **Les constantes voisines ne sont pas recopiées.**
//! [`crate::manager_03::raid::SMALL_HORDE_SIZE`] et
//! [`crate::manager_03::raid::BIG_HORDE_SIZE`] existent déjà avec leur source ;
//! seule `MEDIUM_HORDE_SIZE` manquait, et elle est déclarée ici.

use crate::manager_03::raid::{BIG_HORDE_SIZE, SMALL_HORDE_SIZE};

/// Le seuil haut de `SMALL`, inclus : `raidLevel <= 5` (`ShipSize.java:45`, `:79`).
pub const SMALL_SHIP_SIZE_AMOUNT: i32 = 5;

/// Le seuil bas de `BIG`, **exclu** : `raidLevel < 18` donne encore `MEDIUM`
/// (`ShipSize.java:50`, `:83`).
pub const MEDIUM_SHIP_SIZE_AMOUNT: i32 = 18;

/// `MEDIUM_HORDE_SIZE` (`ColonyConstants.java:85`) : la seule des trois tailles de
/// horde que `crate::manager_03::raid` ne déclare pas, et **ce n'est pas un seuil de
/// navire**.
pub const MEDIUM_HORDE_SIZE: i32 = 10;

/// Le dossier des blueprints de navire (`ShipBasedRaiderUtils.java:42`).
pub const SHIP_FOLDER: &str = "/ships/";

/// Le préfixe commun des blueprints (`AbstractShipRaidEvent.java:185`).
pub const SHIP_FOLDER_ROOT: &str = "decorations";

/// Le nom du navire pirate (`PirateRaidEvent.java:32`).
pub const PIRATE_SHIP: &str = "pirate_ship";

/// Le nom de l'épave noyée (`DrownedPirateRaidEvent.java:42`).
pub const SUNK_SHIP: &str = "sunk_ship";

/// Le nom du navire nordique (`NorsemenShipRaidEvent.java:32`).
pub const NORSEMEN_SHIP: &str = "norsemen_ship";

/// La base de la phrase d'un raid pirate (`TranslationConstants.java:195`) ;
/// `messageID` s'y ajoute sans séparateur.
pub const PIRATE_MESSAGE_BASE: &str = "event.minecolonies.raidmessage_p";

/// La base de la phrase d'un raid noyé (`TranslationConstants.java:197`).
pub const DROWNED_MESSAGE_BASE: &str = "event.minecolonies.raidmessage_u";

/// La clé de sauvegarde de la taille (`AbstractShipRaidEvent.java:68`).
pub const TAG_SHIP_SIZE: &str = "shipSize";

/// Le nombre de raiders à partir duquel une vague de débarquement ne part plus
/// (`AbstractShipRaidEvent.java:279` : `raiders.size() < spawners.size() * 2`) — la
/// moitié du gate est ici, l'autre est le nombre de spawners du navire.
pub const RAIDERS_PER_SPAWNER: usize = 2;

/// Une vague de débarquement : ce qu'un spawner pose d'un coup
/// (`AbstractShipRaidEvent.java:288-290`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three raider types the event spawns, in Java's order
pub struct Wave {
    /// `getNormalRaiderType()`.
    pub normal: i32,
    /// `getArcherRaiderType()`.
    pub archer: i32,
    /// `getBossRaiderType()`.
    pub boss: i32,
}

impl Wave {
    /// Le total d'une vague.
    pub fn total(self) -> i32 {
        self.normal + self.archer + self.boss
    }
}

/// `ShipSize` (`ShipSize.java:8-93`), dans l'ordre de déclaration — qui est aussi
/// l'ordre de l'ordinal sauvegardé.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: mirrors a Java enum, not a `mod_api` type
pub enum ShipSize {
    /// Un sloop, `small_` (`:10`).
    Small,
    /// Un navire, `medium_` (`:11-15`).
    Medium,
    /// Une caravelle, `big_` (`:16-20`).
    Big,
}

impl ShipSize {
    /// Les trois, dans l'ordre de l'énumération Java.
    pub const ALL: [ShipSize; 3] = [ShipSize::Small, ShipSize::Medium, ShipSize::Big];

    /// L'ordinal, celui que `serializeNBT` écrit (`:519`) et que `deserializeNBT`
    /// relit (`:542`).
    pub fn ordinal(self) -> i32 {
        match self {
            ShipSize::Small => 0,
            ShipSize::Medium => 1,
            ShipSize::Big => 2,
        }
    }

    /// Le nom de la constante Java, pour un journal ou un test.
    pub fn java_name(self) -> &'static str {
        match self {
            ShipSize::Small => "SMALL",
            ShipSize::Medium => "MEDIUM",
            ShipSize::Big => "BIG",
        }
    }

    /// `raidLevel` (`:25`, `:61`) — **écrit et jamais lu**, voir la note du module.
    pub fn raid_level(self) -> i32 {
        match self {
            ShipSize::Small => SMALL_HORDE_SIZE,
            ShipSize::Medium => MEDIUM_HORDE_SIZE,
            ShipSize::Big => BIG_HORDE_SIZE,
        }
    }

    /// `schematicPrefix` (`:30`, `ColonyConstants.java:91-93`).
    pub fn schematic_prefix(self) -> &'static str {
        match self {
            ShipSize::Small => "small_",
            ShipSize::Medium => "medium_",
            ShipSize::Big => "big_",
        }
    }

    /// `messageID` (`:35`, `ColonyConstants.java:80-82`).
    pub fn message_id(self) -> i32 {
        match self {
            ShipSize::Small => 1,
            ShipSize::Medium => 2,
            ShipSize::Big => 3,
        }
    }

    /// `spawnerCount` (`:40`, `:61`) — **écrit et jamais lu**, voir la note du
    /// module ; `maxSpawners` est le champ qui compte vraiment.
    pub fn spawner_count(self) -> i32 {
        match self {
            ShipSize::Small => 1,
            ShipSize::Medium => 4,
            ShipSize::Big => 10,
        }
    }

    /// La composition d'une vague (`:55-57`, `:65-67`).
    pub fn wave(self) -> Wave {
        match self {
            ShipSize::Small => Wave {
                normal: 2,
                archer: 0,
                boss: 0,
            },
            ShipSize::Medium => Wave {
                normal: 1,
                archer: 1,
                boss: 1,
            },
            ShipSize::Big => Wave {
                normal: 2,
                archer: 2,
                boss: 1,
            },
        }
    }

    /// Le chemin du blueprint du navire
    /// (`AbstractShipRaidEvent.java:185` : `"decorations" + SHIP_FOLDER +
    /// schematicPrefix + getShipDesc() + ".blueprint"`).
    ///
    /// Le nom du navire n'est pas un fait de la taille : il vient de l'événement
    /// ([`PIRATE_SHIP`], [`SUNK_SHIP`], [`NORSEMEN_SHIP`]).
    pub fn blueprint_path(self, ship: &str) -> String {
        format!(
            "{}{}{}{}.blueprint",
            SHIP_FOLDER_ROOT,
            SHIP_FOLDER,
            self.schematic_prefix(),
            ship
        )
    }

    /// La clé de la phrase du raid, `base + messageID`
    /// (`AbstractShipRaidEvent.java:216`, `DrownedPirateRaidEvent.java:113`).
    ///
    /// La base n'est pas un fait de la taille : [`PIRATE_MESSAGE_BASE`] pour un
    /// navire de surface, [`DROWNED_MESSAGE_BASE`] pour une épave.
    pub fn message_key(self, base: &str) -> String {
        format!("{}{}", base, self.message_id())
    }
}

/// `ShipSize.getShipForRaiderAmount` (`ShipSize.java:76-92`) : la taille pour un
/// **nombre de raiders**.
///
/// Les trois comparaisons de Java, dans son ordre : `<= 5`, puis `< 18`, puis le
/// reste. Un nombre négatif n'a pas de plancher et donne `SMALL` — Java ne teste
/// que par le haut, et le port ne corrige pas ce qu'il n'a pas écrit.
pub fn ship_for_raider_amount(raiders: i32) -> ShipSize {
    if raiders <= SMALL_SHIP_SIZE_AMOUNT {
        ShipSize::Small
    } else if raiders < MEDIUM_SHIP_SIZE_AMOUNT {
        ShipSize::Medium
    } else {
        ShipSize::Big
    }
}

/// Le seul décalage de la moitié « raiders » de ce fichier :
/// `AbstractShipRaidEvent.java:279` n'ouvre une vague que tant que
/// `raiders < spawners * 2`.
///
/// `spawners` est `spawners.size()`, c'est-à-dire le nombre de spawners **du
/// navire** trouvés dans le blueprint, pas `ShipSize.spawnerCount`.
pub fn landing_allowed(raiders: usize, spawners: usize) -> bool {
    raiders < spawners.saturating_mul(RAIDERS_PER_SPAWNER)
}

/// Pourquoi une taille relue est refusée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one way to be wrong, and it carries the value that was wrong
pub enum Refusal {
    /// Un ordinal qu'aucune des trois constantes n'occupe : `ShipSize.values()[i]`
    /// (`:542`) lèverait `ArrayIndexOutOfBoundsException`.
    UnknownOrdinal { ordinal: i32 },
}

impl Refusal {
    /// Le nom du refus, pour un journal ou un test.
    pub fn name(self) -> &'static str {
        match self {
            Refusal::UnknownOrdinal { .. } => "unknown_ship_size",
        }
    }
}

/// `shipSize = ShipSize.values()[compound.getInt(TAG_SHIPSIZE)]`
/// (`AbstractShipRaidEvent.java:542`), avec le refus nommé là où Java lève.
///
/// **L'absence de tag n'est pas un refus** : `CompoundTag.getInt` rend `0` sur un
/// tag absent, donc une sauvegarde sans `shipSize` relit un `SMALL` — un navire qui
/// rétrécit en silence. Le port ne peut pas distinguer les deux par cette entrée ;
/// [`from_saved_ordinal`] nomme la valeur qu'il a reçue, et un appelant qui tient le
/// compound peut lire le tag lui-même pour savoir s'il était là.
pub fn from_saved_ordinal(ordinal: i32) -> Result<ShipSize, Refusal> {
    match ordinal {
        0 => Ok(ShipSize::Small),
        1 => Ok(ShipSize::Medium),
        2 => Ok(ShipSize::Big),
        other => Err(Refusal::UnknownOrdinal { ordinal: other }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_sizes_keep_their_ordinals_because_the_save_stores_them() {
        assert_eq!(
            ShipSize::ALL.map(ShipSize::ordinal),
            [0, 1, 2],
            "`:519` écrit `shipSize.ordinal()`, `:542` le relit : l'ordre est le contrat"
        );
        assert_eq!(
            ShipSize::ALL.map(ShipSize::java_name),
            ["SMALL", "MEDIUM", "BIG"],
            "les noms de l'énumération, dans son ordre"
        );
    }

    #[test]
    fn five_raiders_is_a_small_ship_and_six_is_already_a_medium_one() {
        assert_eq!(ship_for_raider_amount(0), ShipSize::Small);
        assert_eq!(ship_for_raider_amount(5), ShipSize::Small, "`<= 5` (`:79`)");
        assert_eq!(
            ship_for_raider_amount(6),
            ShipSize::Medium,
            "`<= 5` est dépassé d'un, donc la deuxième branche"
        );
    }

    #[test]
    fn seventeen_raiders_is_a_medium_ship_and_eighteen_is_a_big_one() {
        assert_eq!(
            ship_for_raider_amount(17),
            ShipSize::Medium,
            "`< 18` (`:83`) : 17 passe encore"
        );
        assert_eq!(
            ship_for_raider_amount(18),
            ShipSize::Big,
            "18 n'est pas < 18, donc `BIG`"
        );
        assert_eq!(ship_for_raider_amount(10_000), ShipSize::Big);
    }

    #[test]
    fn a_negative_raider_count_has_no_floor_and_falls_into_small() {
        for raiders in [-1, -18, i32::MIN] {
            assert_eq!(
                ship_for_raider_amount(raiders),
                ShipSize::Small,
                "aucune borne basse dans Java, et le port n'en invente pas"
            );
        }
    }

    #[test]
    fn ten_raiders_is_the_medium_horde_size_and_still_a_medium_ship() {
        // Le piège du module : 10 == MEDIUM_HORDE_SIZE, mais le seuil du navire est
        // 18. Confondre les deux constantes ferait de ce raid un `BIG`.
        assert_eq!(ship_for_raider_amount(MEDIUM_HORDE_SIZE), ShipSize::Medium);
        assert_eq!(
            ship_for_raider_amount(MEDIUM_HORDE_SIZE),
            ShipSize::Medium,
            "10 est le champ `raidLevel` de `MEDIUM`, pas le seuil de l'échelle"
        );
        assert_ne!(
            ship_for_raider_amount(MEDIUM_HORDE_SIZE),
            ShipSize::Big,
            "utiliser `MEDIUM_HORDE_SIZE` comme seuil changerait la taille du navire"
        );
    }

    #[test]
    fn the_message_id_is_a_suffix_on_the_pirate_or_drowned_base() {
        assert_eq!(
            ShipSize::Small.message_key(PIRATE_MESSAGE_BASE),
            "event.minecolonies.raidmessage_p1"
        );
        assert_eq!(
            ShipSize::Medium.message_key(PIRATE_MESSAGE_BASE),
            "event.minecolonies.raidmessage_p2"
        );
        assert_eq!(
            ShipSize::Big.message_key(DROWNED_MESSAGE_BASE),
            "event.minecolonies.raidmessage_u3",
            "l'épave a sa propre base (`TranslationConstants.java:197`)"
        );
        // Le message 4 existe (`ColonyConstants.java:83`, « galleon ») mais aucune
        // taille de navire ne le produit : c'est la horde de terre qui l'utilise
        // (`barbarianEvent/Horde.java:67-77`).
        assert!(ShipSize::ALL.iter().all(|size| size.message_id() <= 3));
    }

    #[test]
    fn the_schematic_prefix_names_the_blueprint_under_the_ships_folder() {
        assert_eq!(
            ShipSize::Small.blueprint_path(PIRATE_SHIP),
            "decorations/ships/small_pirate_ship.blueprint"
        );
        assert_eq!(
            ShipSize::Medium.blueprint_path(SUNK_SHIP),
            "decorations/ships/medium_sunk_ship.blueprint"
        );
        assert_eq!(
            ShipSize::Big.blueprint_path(NORSEMEN_SHIP),
            "decorations/ships/big_norsemen_ship.blueprint"
        );
    }

    #[test]
    fn a_small_wave_is_two_normal_raiders_and_no_archer_and_no_boss() {
        assert_eq!(
            ShipSize::Small.wave(),
            Wave {
                normal: 2,
                archer: 0,
                boss: 0
            },
            "`:10` : `1, 2, 0, 0` — un spawner, deux raiders, rien d'autre"
        );
        assert_eq!(ShipSize::Small.wave().total(), 2);

        assert_eq!(
            ShipSize::Medium.wave(),
            Wave {
                normal: 1,
                archer: 1,
                boss: 1
            },
            "`:11-15` : un de chaque par spawner"
        );
        assert_eq!(ShipSize::Medium.wave().total(), 3);

        assert_eq!(
            ShipSize::Big.wave(),
            Wave {
                normal: 2,
                archer: 2,
                boss: 1
            },
            "`:16-20` : deux normaux, deux archers, un chef"
        );
        assert_eq!(ShipSize::Big.wave().total(), 5);
    }

    #[test]
    fn the_two_fields_nothing_reads_still_carry_their_values() {
        // `raidLevel` et `spawnerCount` : portés pour être fidèles à l'énumération,
        // lus par aucun code — ni celui de Java, ni celui d'ici.
        assert_eq!(
            ShipSize::ALL.map(ShipSize::raid_level),
            [SMALL_HORDE_SIZE, MEDIUM_HORDE_SIZE, BIG_HORDE_SIZE],
            "`:10-20` : 5, 10, 20"
        );
        assert_eq!(
            ShipSize::ALL.map(ShipSize::spawner_count),
            [1, 4, 10],
            "`:10-20` : le compte que `spawners.size()` remplace"
        );
    }

    #[test]
    fn a_saved_ordinal_reads_back_and_an_impossible_one_is_refused_by_name() {
        assert_eq!(from_saved_ordinal(0), Ok(ShipSize::Small));
        assert_eq!(from_saved_ordinal(1), Ok(ShipSize::Medium));
        assert_eq!(from_saved_ordinal(2), Ok(ShipSize::Big));
        assert_eq!(
            from_saved_ordinal(3),
            Err(Refusal::UnknownOrdinal { ordinal: 3 }),
            "`ShipSize.values()[3]` lève chez Java ; ici le refus a un nom"
        );
        assert_eq!(
            from_saved_ordinal(-1),
            Err(Refusal::UnknownOrdinal { ordinal: -1 })
        );
        let refusal = Refusal::UnknownOrdinal { ordinal: 3 };
        assert_eq!(refusal.name(), "unknown_ship_size");
        // L'ordinal absent d'un compound rend 0 (`CompoundTag.getInt`), donc un
        // `SMALL` silencieux : c'est la même entrée que ci-dessus, et le port ne
        // peut pas la distinguer d'un vrai `SMALL` — le module le dit.
        assert_eq!(from_saved_ordinal(0), Ok(ShipSize::Small));
    }

    #[test]
    fn a_wave_lands_only_while_the_raiders_stay_under_twice_the_spawners() {
        // `:279` : `raiders.size() < spawners.size() * 2`.
        assert!(landing_allowed(0, 1), "un spawner, aucun raider : ça débarque");
        assert!(landing_allowed(1, 1));
        assert!(
            !landing_allowed(2, 1),
            "deux raiders pour un spawner : la vague est pleine"
        );
        assert!(landing_allowed(3, 2));
        assert!(!landing_allowed(4, 2));
        assert!(
            !landing_allowed(usize::MAX, 0),
            "aucun spawner : le produit ne déborde pas, il refuse"
        );
    }
}
