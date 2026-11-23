//! La table d'enregistrement : quel but, à quelle priorité, avec quels drapeaux.
//!
//! Java référence : les quatre `initTasks`/`registerGoals` qui alimentent un
//! `CustomGoalSelector`, plus les trois `setFlags` du dépôt MineColonies.
//!
//! **Une priorité n'est pas un rang** — c'est le constat que
//! [`crate::entity_mobs_behaviour::goals`] fait déjà pour les monstres (« une
//! priorité Java n'est pas un rang, c'est une clé ») et qui vaut ici pour les
//! quatre entités : les chevaux sautent de `0` à `3`, le citoyen a **deux** buts
//! en `0` et le visiteur deux en `1`. Une table de ce module n'est donc jamais
//! « 1..n » ; [`ambiguities`] vérifie ce qui est réellement vérifiable : que deux
//! buts de **même priorité et de même sélecteur** ne réclament pas le même
//! drapeau, parce que ce cas-là est tranché par l'ordre d'itération
//! (`CustomGoalSelector.java:186` : `canBeReplacedBy` est *strict*, donc à
//! priorité égale personne ne remplace personne et le premier visité démarre).
//!
//! **Les drapeaux sont portés par le genre de but, pas par la ligne.** Une ligne
//! ne dit que `priorité`, `but`, `ligne Java` : les drapeaux viennent de
//! [`GoalKind::flags`], qui cite son propre fichier. Deux conséquences : la table
//! ne peut pas se contredire avec elle-même, et une ligne conditionnelle
//! (`RandomStandGoal`, `canPerformRearing()`) reste une ligne.
//!
//! **Ce qui n'est pas mesuré ici est marqué comme tel.** Les buts vanilla
//! (`FloatGoal`, `OpenDoorGoal`, `FollowParentGoal`, `BreedGoal`,
//! `LookAtPlayerGoal`, `RandomLookAroundGoal`, `RandomStandGoal`,
//! `WaterAvoidingRandomStrollGoal`, `NearestAttackableTargetGoal`) ne sont pas
//! dans ce checkout : leurs drapeaux sont donnés par **la classe vanilla**, et
//! [`GoalKind::flags_source`] le dit au lieu de citer une ligne inventée.

use super::flags::{Flag, Flags};

/// Les deux sélecteurs de vanilla : `goalSelector` et `targetSelector`.
///
/// `crate::entity_mobs_behaviour::goals::Selector` nomme la même paire ; ce module
/// utilise `Lane` pour qu'il n'y ait pas deux types `Selector` dans le crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: vanilla `Mob` has exactly these two selectors
pub enum Lane {
    /// `goalSelector` — ce que l'entité fait.
    Goals,
    /// `targetSelector` — ce qu'elle poursuit.
    Targets,
}

/// Un genre de but : sa classe Java, ses drapeaux, son sélecteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: the goals the four wrapping entities register, not all of vanilla
pub enum GoalKind {
    /// `EntityAIFloat` (`minimal/EntityAIFloat.java`) — flotte, et sort de l'eau.
    /// Étend `FloatGoal` sans toucher aux drapeaux (`:16`), donc `JUMP`.
    FloatMinecolonies,
    /// `FloatGoal` vanilla, tel quel (`VisitorCitizen.java:141`).
    FloatVanilla,
    /// `EntityAIInteractToggleAble` — ouvre clôtures, trappes et portes.
    /// **Aucun drapeau** : le fichier (`:34`) n'appelle jamais `setFlags`, et
    /// `grep setFlags src/main/java` ne rend que quatre sites, aucun chez lui.
    InteractToggleAble,
    /// `LookAtEntityInteractGoal(Player)` — regarde **et** s'approche
    /// (`LookAtEntityInteractGoal.java:17` : `LOOK|MOVE`).
    LookPlayerInteract,
    /// `LookAtEntityInteractGoal(EntityCitizen)` — même classe, même drapeaux.
    LookCitizenInteract,
    /// `LookAtEntityGoal(LivingEntity)` — regarde seulement
    /// (`LookAtEntityGoal.java:45` : `LOOK`).
    LookLiving,
    /// `OpenDoorGoal` vanilla — `MOVE`, par `DoorInteractGoal`.
    OpenDoor,
    /// `FollowParentGoal` vanilla — `MOVE`.
    FollowParent,
    /// `BreedGoal` vanilla — `MOVE|LOOK`.
    Breed,
    /// `ReturnToStableGoal` — `MOVE|LOOK` (`ReturnToStableGoal.java:109`).
    ReturnToStable,
    /// `CavalryStrollGoal`, qui étend `WaterAvoidingRandomStrollGoal` — `MOVE`.
    Stroll,
    /// `LookAtPlayerGoal` vanilla — `LOOK`.
    LookPlayerVanilla,
    /// `RandomLookAroundGoal` vanilla — `LOOK`.
    RandomLookAround,
    /// `RandomStandGoal` vanilla (cheval qui se cabre) — `JUMP`.
    RandomStand,
    /// `EntityMercenaryAI` (`:25` : `extends Goal`, aucun `setFlags`) —
    /// **aucun drapeau**, comme `InteractToggleAble`.
    MercenaryAi,
    /// `NearestAttackableTargetGoal(EntityCitizen)` — `TARGET`.
    NearestCitizen,
    /// `NearestAttackableTargetGoal(EntityMercenary)` — `TARGET`.
    NearestMercenary,
}

impl GoalKind {
    /// La classe Java, pour un rapport lisible.
    pub const fn java_class(self) -> &'static str {
        match self {
            GoalKind::FloatMinecolonies => "EntityAIFloat",
            GoalKind::FloatVanilla => "FloatGoal",
            GoalKind::InteractToggleAble => "EntityAIInteractToggleAble",
            GoalKind::LookPlayerInteract => "LookAtEntityInteractGoal(Player)",
            GoalKind::LookCitizenInteract => "LookAtEntityInteractGoal(EntityCitizen)",
            GoalKind::LookLiving => "LookAtEntityGoal(LivingEntity)",
            GoalKind::OpenDoor => "OpenDoorGoal",
            GoalKind::FollowParent => "FollowParentGoal",
            GoalKind::Breed => "BreedGoal",
            GoalKind::ReturnToStable => "ReturnToStableGoal",
            GoalKind::Stroll => "CavalryStrollGoal",
            GoalKind::LookPlayerVanilla => "LookAtPlayerGoal",
            GoalKind::RandomLookAround => "RandomLookAroundGoal",
            GoalKind::RandomStand => "RandomStandGoal",
            GoalKind::MercenaryAi => "EntityMercenaryAI",
            GoalKind::NearestCitizen => "NearestAttackableTargetGoal(EntityCitizen)",
            GoalKind::NearestMercenary => "NearestAttackableTargetGoal(EntityMercenary)",
        }
    }

    /// Les drapeaux que le but réclame — ce que la ligne ne dit pas et que le
    /// genre de but porte.
    pub const fn flags(self) -> Flags {
        match self {
            // `EntityAIFloat.java:16` : `extends FloatGoal`, aucun `setFlags`.
            GoalKind::FloatMinecolonies | GoalKind::FloatVanilla => Flags::of(&[Flag::Jump]),
            // `EntityAIInteractToggleAble.java:34` : `extends Goal`, aucun
            // `setFlags` — c'est le `!hasFlags` de `CustomGoalSelector.java:209`.
            GoalKind::InteractToggleAble | GoalKind::MercenaryAi => Flags::NONE,
            GoalKind::LookPlayerInteract | GoalKind::LookCitizenInteract => {
                Flags::of(&[Flag::Move, Flag::Look])
            }
            GoalKind::LookLiving | GoalKind::LookPlayerVanilla | GoalKind::RandomLookAround => {
                Flags::of(&[Flag::Look])
            }
            GoalKind::OpenDoor | GoalKind::FollowParent | GoalKind::Stroll => {
                Flags::of(&[Flag::Move])
            }
            GoalKind::Breed | GoalKind::ReturnToStable => Flags::of(&[Flag::Move, Flag::Look]),
            GoalKind::RandomStand => Flags::of(&[Flag::Jump]),
            GoalKind::NearestCitizen | GoalKind::NearestMercenary => {
                Flags::of(&[Flag::Target])
            }
        }
    }

    /// D'où viennent les drapeaux : une ligne du checkout, ou la classe vanilla.
    pub const fn flags_source(self) -> &'static str {
        match self {
            GoalKind::FloatMinecolonies => {
                "EntityAIFloat.java:16 (extends FloatGoal, sans setFlags) + vanilla FloatGoal"
            }
            GoalKind::InteractToggleAble => {
                "EntityAIInteractToggleAble.java:34 (extends Goal, aucun setFlags)"
            }
            GoalKind::LookPlayerInteract | GoalKind::LookCitizenInteract => {
                "LookAtEntityInteractGoal.java:17"
            }
            GoalKind::LookLiving => "LookAtEntityGoal.java:45",
            GoalKind::ReturnToStable => "ReturnToStableGoal.java:109",
            GoalKind::MercenaryAi => "EntityMercenaryAI.java:25 (extends Goal, aucun setFlags)",
            GoalKind::FloatVanilla
            | GoalKind::OpenDoor
            | GoalKind::FollowParent
            | GoalKind::Breed
            | GoalKind::Stroll
            | GoalKind::LookPlayerVanilla
            | GoalKind::RandomLookAround
            | GoalKind::RandomStand
            | GoalKind::NearestCitizen
            | GoalKind::NearestMercenary => "vanilla",
        }
    }

    /// Le sélecteur où le but atterrit.
    pub const fn lane(self) -> Lane {
        match self {
            GoalKind::NearestCitizen | GoalKind::NearestMercenary => Lane::Targets,
            _ => Lane::Goals,
        }
    }
}

/// Une ligne de table : `addGoal(<priorité>, new <but>)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registration {
    /// La clé du `addGoal` — un entier libre, pas un rang.
    pub priority: i32,
    /// Ce qui est enregistré.
    pub kind: GoalKind,
    /// `fichier.java:ligne` de l'appel `addGoal`.
    pub java: &'static str,
    /// La condition d'enregistrement, quand il y en a une.
    pub when: Option<&'static str>,
}

/// Une table : une entité, son fichier, ses lignes dans l'ordre du code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table {
    /// L'entité qui possède le sélecteur.
    pub entity: &'static str,
    /// `fichier.java:lignes` de la méthode qui remplit la table.
    pub java: &'static str,
    /// Les lignes, dans l'ordre d'enregistrement.
    pub rows: &'static [Registration],
}

// ---------------------------------------------------------------------------
// Citoyen — `EntityCitizen.initTasks`, `EntityCitizen.java:350-355`
// ---------------------------------------------------------------------------

/// `int priority = 0;` (`:350`), puis deux buts en `0`, puis `1`, `2`, `3`
/// (`++priority` seulement à partir de `:353`).
///
/// Les deux buts de regard réclament **les mêmes** drapeaux (`LOOK|MOVE`) à deux
/// priorités voisines : quand les deux veulent tourner, celui de `1` gagne
/// toujours, `canBeReplacedBy` étant strict (`:186`) ; celui de `2` ne tourne que
/// tant que `1` ne tourne pas. Que les deux refusent souvent est une autre
/// affaire : `LookAtEntityGoal.java:48` tire `ColonyConstants.rand`.
pub const CITIZEN: Table = Table {
    entity: "EntityCitizen",
    java: "core/entity/citizen/EntityCitizen.java:350-355",
    rows: &[
        Registration {
            priority: 0,
            kind: GoalKind::FloatMinecolonies,
            java: "core/entity/citizen/EntityCitizen.java:351",
            when: None,
        },
        Registration {
            priority: 0,
            kind: GoalKind::InteractToggleAble,
            java: "core/entity/citizen/EntityCitizen.java:352",
            when: None,
        },
        Registration {
            priority: 1,
            kind: GoalKind::LookPlayerInteract,
            java: "core/entity/citizen/EntityCitizen.java:353",
            when: None,
        },
        Registration {
            priority: 2,
            kind: GoalKind::LookCitizenInteract,
            java: "core/entity/citizen/EntityCitizen.java:354",
            when: None,
        },
        Registration {
            priority: 3,
            kind: GoalKind::LookLiving,
            java: "core/entity/citizen/EntityCitizen.java:355",
            when: None,
        },
    ],
};

// ---------------------------------------------------------------------------
// Visiteur — `VisitorCitizen.initTasks`, `VisitorCitizen.java:140-146`
// ---------------------------------------------------------------------------

/// Deux buts en `1` : `OpenDoorGoal` (`MOVE`, `:142`) et `EntityAIInteractToggleAble`
/// (**aucun**, `:143`). Ils ne se disputent rien, donc la table est saine ; c'est
/// l'exemple réel de ce que la mission appelle « drapeaux qui se contredisent » —
/// ici, ils ne se contredisent pas, et [`ambiguities`] doit le dire.
pub const VISITOR: Table = Table {
    entity: "VisitorCitizen",
    java: "core/entity/visitor/VisitorCitizen.java:140-146",
    rows: &[
        Registration {
            priority: 0,
            kind: GoalKind::FloatVanilla,
            java: "core/entity/visitor/VisitorCitizen.java:141",
            when: None,
        },
        Registration {
            priority: 1,
            kind: GoalKind::OpenDoor,
            java: "core/entity/visitor/VisitorCitizen.java:142",
            when: None,
        },
        Registration {
            priority: 1,
            kind: GoalKind::InteractToggleAble,
            java: "core/entity/visitor/VisitorCitizen.java:143",
            when: None,
        },
        Registration {
            priority: 2,
            kind: GoalKind::LookPlayerInteract,
            java: "core/entity/visitor/VisitorCitizen.java:144",
            when: None,
        },
        Registration {
            priority: 3,
            kind: GoalKind::LookCitizenInteract,
            java: "core/entity/visitor/VisitorCitizen.java:145",
            when: None,
        },
        Registration {
            priority: 4,
            kind: GoalKind::LookLiving,
            java: "core/entity/visitor/VisitorCitizen.java:146",
            when: None,
        },
    ],
};

// ---------------------------------------------------------------------------
// Cheval de cavalerie — `CavalryHorseEntity.registerGoals`, `:188-198`
// ---------------------------------------------------------------------------

/// Les priorités sautent (`0`, `3`, `4`, `6`, `7`, `8`, `9`, `10`) : rien à voir
/// avec un rang, ce sont les clés de vanilla (`CavalryHorseEntity` étend `Horse`).
/// La dernière ligne est **conditionnelle** : `if (this.canPerformRearing())`
/// (`:196`).
pub const CAVALRY_HORSE: Table = Table {
    entity: "CavalryHorseEntity",
    java: "core/entity/other/cavalry/CavalryHorseEntity.java:186-199",
    rows: &[
        Registration {
            priority: 0,
            kind: GoalKind::FloatVanilla,
            java: "core/entity/other/cavalry/CavalryHorseEntity.java:188",
            when: None,
        },
        Registration {
            priority: 3,
            kind: GoalKind::FollowParent,
            java: "core/entity/other/cavalry/CavalryHorseEntity.java:189",
            when: None,
        },
        Registration {
            priority: 4,
            kind: GoalKind::Breed,
            java: "core/entity/other/cavalry/CavalryHorseEntity.java:190",
            when: None,
        },
        Registration {
            priority: 6,
            kind: GoalKind::ReturnToStable,
            java: "core/entity/other/cavalry/CavalryHorseEntity.java:191",
            when: None,
        },
        Registration {
            priority: 7,
            kind: GoalKind::Stroll,
            java: "core/entity/other/cavalry/CavalryHorseEntity.java:192",
            when: None,
        },
        Registration {
            priority: 8,
            kind: GoalKind::LookPlayerVanilla,
            java: "core/entity/other/cavalry/CavalryHorseEntity.java:193",
            when: None,
        },
        Registration {
            priority: 9,
            kind: GoalKind::RandomLookAround,
            java: "core/entity/other/cavalry/CavalryHorseEntity.java:194",
            when: None,
        },
        Registration {
            priority: 10,
            kind: GoalKind::RandomStand,
            java: "core/entity/other/cavalry/CavalryHorseEntity.java:198",
            when: Some("canPerformRearing()"),
        },
    ],
};

// ---------------------------------------------------------------------------
// Cibles hostiles — `EventHandler.onEntityAdded`, `:143-145`
// ---------------------------------------------------------------------------

/// Sur le `targetSelector` d'un `Enemy` qui n'est pas une entité MineColonies :
/// deux `NearestAttackableTargetGoal`, en `6` et `7`, tous deux `TARGET`, donc
/// parfaitement compatibles (`:40` n'interdit qu'un but par drapeau). La condition
/// est `mobAttackCitizens` (`:140`) **et** `!(instanceof AbstractFastMinecoloniesEntity)`
/// (`:142`).
pub const HOSTILE_TARGETS: Table = Table {
    entity: "Enemy (tout mob hostile)",
    java: "core/event/EventHandler.java:140-145",
    rows: &[
        Registration {
            priority: 6,
            kind: GoalKind::NearestCitizen,
            java: "core/event/EventHandler.java:143",
            when: Some("mobAttackCitizens && !(mob instanceof AbstractFastMinecoloniesEntity)"),
        },
        Registration {
            priority: 7,
            kind: GoalKind::NearestMercenary,
            java: "core/event/EventHandler.java:145",
            when: Some("mobAttackCitizens && !(mob instanceof AbstractFastMinecoloniesEntity)"),
        },
    ],
};

/// Les quatre tables mesurées.
pub const TABLES: [Table; 4] = [CITIZEN, VISITOR, CAVALRY_HORSE, HOSTILE_TARGETS];

// ---------------------------------------------------------------------------
// Ce qu'on peut vérifier d'une table
// ---------------------------------------------------------------------------

/// Un défaut nommé d'une table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two ways two rows can contradict each other here
pub enum Ambiguity {
    /// Deux lignes de même priorité, même sélecteur, drapeaux qui se croisent.
    ///
    /// Java ne refuse pas ce cas : `canBeReplacedBy` est strict (`:186`), donc le
    /// premier but visité des deux démarre et le second attend. C'est un ex æquo
    /// tranché par l'ordre d'itération — le port le nomme au lieu de le subir.
    Tie {
        /// Indice de la première ligne.
        first: usize,
        /// Indice de la seconde.
        second: usize,
        /// Les drapeaux qu'elles se disputent.
        shared: Flags,
    },
    /// Le même but, deux fois, à la même priorité et dans le même sélecteur :
    /// une faute de frappe que Java accepte (`:135` crée deux `WrappedGoal`) et
    /// qui donne deux entrées pour un seul état `isRunning`.
    Twin {
        /// Indice de la première ligne.
        first: usize,
        /// Indice de la seconde.
        second: usize,
        /// Le but dupliqué.
        kind: GoalKind,
    },
}

impl Ambiguity {
    /// La ligne, pour un rapport.
    pub fn describe(self) -> String {
        match self {
            Ambiguity::Tie {
                first,
                second,
                shared,
            } => format!(
                "lignes {first} et {second} : même priorité, drapeaux {shared} en commun — \
                 l'ordre d'itération décide (CustomGoalSelector.java:186)"
            ),
            Ambiguity::Twin {
                first,
                second,
                kind,
            } => format!(
                "lignes {first} et {second} : {} enregistré deux fois à la même priorité \
                 (CustomGoalSelector.java:135 crée deux entrées)",
                kind.java_class()
            ),
        }
    }
}

/// Les défauts d'une table : ex æquo et doublons.
///
/// Une table vide n'a aucun défaut ; les quatre tables mesurées non plus (voir
/// `tests.rs`, qui l'exige). Le contrôle est **non bloquant** : Java accepterait
/// ces tables, le port se contente de les nommer.
///
/// **Un croisement buts/cibles ne peut pas arriver ici** : `lane()` et `flags()`
/// sont deux propriétés du *genre* de but, et seuls les deux `Nearest*` portent
/// `TARGET`. Chaque sélecteur `new CustomGoalSelector(...)` ayant son propre
/// `flagGoalsArray` (`:42`), un but et une cible ne se disputent de toute façon
/// jamais un drapeau.
pub fn ambiguities(table: &[Registration]) -> Vec<Ambiguity> {
    let mut out = Vec::new();
    for i in 0..table.len() {
        for j in (i + 1)..table.len() {
            let a = table[i];
            let b = table[j];
            if a.kind.lane() != b.kind.lane() || a.priority != b.priority {
                continue;
            }
            if a.kind == b.kind {
                out.push(Ambiguity::Twin {
                    first: i,
                    second: j,
                    kind: a.kind,
                });
                continue;
            }
            let shared = a.kind.flags().intersection(b.kind.flags());
            if !shared.is_empty() {
                out.push(Ambiguity::Tie {
                    first: i,
                    second: j,
                    shared,
                });
            }
        }
    }
    out
}

/// Les lignes d'un sélecteur, dans l'ordre d'enregistrement.
pub fn in_lane(table: &[Registration], lane: Lane) -> impl Iterator<Item = (usize, Registration)> {
    table
        .iter()
        .copied()
        .enumerate()
        .filter(move |(_, row)| row.kind.lane() == lane)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Les quatre tables sont celles que le Java enregistre, ligne pour ligne.
    #[test]
    fn the_citizen_table_is_the_five_java_lines() {
        assert_eq!(CITIZEN.rows.len(), 5);
        let priorities: Vec<i32> = CITIZEN.rows.iter().map(|row| row.priority).collect();
        // `int priority = 0` (`:350`), deux buts en `0`, puis `++priority`.
        assert_eq!(priorities, vec![0, 0, 1, 2, 3]);
        assert_eq!(CITIZEN.rows[0].kind, GoalKind::FloatMinecolonies);
        assert_eq!(CITIZEN.rows[1].kind, GoalKind::InteractToggleAble);
        assert_eq!(CITIZEN.rows[4].kind, GoalKind::LookLiving);
    }

    // `VisitorCitizen.java:141-146` : deux buts partagent `1` (`:142` et `:143`)
    // parce que `:143` ne fait pas `++priority`.
    #[test]
    fn the_visitor_table_has_two_goals_on_priority_one() {
        assert_eq!(VISITOR.rows.len(), 6);
        let one: Vec<GoalKind> = VISITOR
            .rows
            .iter()
            .filter(|row| row.priority == 1)
            .map(|row| row.kind)
            .collect();
        assert_eq!(one, vec![GoalKind::OpenDoor, GoalKind::InteractToggleAble]);
        assert_eq!(VISITOR.rows[5].priority, 4);
    }

    // `CavalryHorseEntity.java:188-198` : les clés de vanilla, avec des trous.
    #[test]
    fn the_horse_table_jumps_from_zero_to_three() {
        let priorities: Vec<i32> = CAVALRY_HORSE.rows.iter().map(|row| row.priority).collect();
        assert_eq!(priorities, vec![0, 3, 4, 6, 7, 8, 9, 10]);
        let conditional: Vec<GoalKind> = CAVALRY_HORSE
            .rows
            .iter()
            .filter(|row| row.when.is_some())
            .map(|row| row.kind)
            .collect();
        assert_eq!(conditional, vec![GoalKind::RandomStand]);
    }

    // `EventHandler.java:143-145` : deux cibles, sur le `targetSelector`.
    #[test]
    fn the_hostile_table_targets_the_two_minecolonies_entities() {
        assert_eq!(HOSTILE_TARGETS.rows.len(), 2);
        for row in HOSTILE_TARGETS.rows {
            assert_eq!(row.kind.lane(), Lane::Targets);
            assert!(row.kind.flags().contains(Flag::Target));
        }
    }

    // Une table mesurée ne se contredit pas : c'est le contrôle que la mission
    // demande, et il doit rendre zéro sur les quatre.
    #[test]
    fn no_measured_table_is_ambiguous() {
        for table in TABLES {
            assert_eq!(
                ambiguities(table.rows),
                Vec::new(),
                "{} ({})",
                table.entity,
                table.java
            );
        }
    }

    // Un ex æquo fabriqué est refusé et **nommé avec les drapeaux en cause**.
    #[test]
    fn a_tie_on_the_same_flag_is_named() {
        let table = [
            Registration {
                priority: 2,
                kind: GoalKind::LookLiving,
                java: "test:1",
                when: None,
            },
            Registration {
                priority: 2,
                kind: GoalKind::LookPlayerInteract,
                java: "test:2",
                when: None,
            },
        ];
        let found = ambiguities(&table);
        assert_eq!(
            found,
            vec![Ambiguity::Tie {
                first: 0,
                second: 1,
                shared: Flags::of(&[Flag::Look]),
            }]
        );
        assert!(found[0].describe().contains("LOOK"));
    }

    // Le même but deux fois : deux entrées, un seul `isRunning`.
    #[test]
    fn a_duplicated_goal_is_a_twin_not_a_tie() {
        let table = [
            Registration {
                priority: 1,
                kind: GoalKind::InteractToggleAble,
                java: "test:1",
                when: None,
            },
            Registration {
                priority: 1,
                kind: GoalKind::InteractToggleAble,
                java: "test:2",
                when: None,
            },
        ];
        assert_eq!(
            ambiguities(&table),
            vec![Ambiguity::Twin {
                first: 0,
                second: 1,
                kind: GoalKind::InteractToggleAble,
            }]
        );
    }

    // Deux buts sans drapeau en même priorité ne se disputent rien : la table du
    // visiteur le prouve, un cas fabriqué le confirme.
    #[test]
    fn two_flagless_goals_never_conflict() {
        let table = [
            Registration {
                priority: 1,
                kind: GoalKind::InteractToggleAble,
                java: "test:1",
                when: None,
            },
            Registration {
                priority: 1,
                kind: GoalKind::MercenaryAi,
                java: "test:2",
                when: None,
            },
        ];
        assert_eq!(ambiguities(&table), Vec::new());
    }

    // Un drapeau réclamé des deux côtés de la frontière buts/cibles est
    // **impossible** à fabriquer avec cet enum : `lane()` et `flags()` viennent
    // tous deux du genre de but, et seuls les deux `Nearest*` portent `TARGET`.
    // Le test fige cette impossibilité plutôt que de la supposer.
    #[test]
    fn no_kind_claims_target_outside_the_target_lane() {
        let kinds = [
            GoalKind::FloatMinecolonies,
            GoalKind::FloatVanilla,
            GoalKind::InteractToggleAble,
            GoalKind::LookPlayerInteract,
            GoalKind::LookCitizenInteract,
            GoalKind::LookLiving,
            GoalKind::OpenDoor,
            GoalKind::FollowParent,
            GoalKind::Breed,
            GoalKind::ReturnToStable,
            GoalKind::Stroll,
            GoalKind::LookPlayerVanilla,
            GoalKind::RandomLookAround,
            GoalKind::RandomStand,
            GoalKind::MercenaryAi,
            GoalKind::NearestCitizen,
            GoalKind::NearestMercenary,
        ];
        for kind in kinds {
            assert_eq!(
                kind.flags().contains(Flag::Target),
                kind.lane() == Lane::Targets,
                "{}",
                kind.java_class()
            );
        }
    }

    // Les drapeaux déclarés par la table sont ceux des fichiers, pas des
    // suppositions : chaque genre dit d'où il les tient.
    #[test]
    fn every_kind_names_where_its_flags_come_from() {
        let kinds = [
            GoalKind::FloatMinecolonies,
            GoalKind::FloatVanilla,
            GoalKind::InteractToggleAble,
            GoalKind::LookPlayerInteract,
            GoalKind::LookCitizenInteract,
            GoalKind::LookLiving,
            GoalKind::OpenDoor,
            GoalKind::FollowParent,
            GoalKind::Breed,
            GoalKind::ReturnToStable,
            GoalKind::Stroll,
            GoalKind::LookPlayerVanilla,
            GoalKind::RandomLookAround,
            GoalKind::RandomStand,
            GoalKind::MercenaryAi,
            GoalKind::NearestCitizen,
            GoalKind::NearestMercenary,
        ];
        for kind in kinds {
            let source = kind.flags_source();
            assert!(!source.is_empty());
            // Une source est soit une ligne du checkout, soit « vanilla » — jamais
            // un fichier inventé.
            assert!(
                source == "vanilla" || source.contains(".java:"),
                "{} : {source}",
                kind.java_class()
            );
        }
    }

    // Les deux buts flagless portent bien l'ensemble vide, ceux qui réclament
    // LOOK le portent : contrôle croisé avec `flags.rs`.
    #[test]
    fn the_measured_flag_sets_are_the_ones_the_java_sets() {
        assert!(GoalKind::LookPlayerInteract
            .flags()
            .contains(Flag::Move));
        assert!(GoalKind::LookCitizenInteract.flags().contains(Flag::Look));
        assert_eq!(GoalKind::LookLiving.flags().to_string(), "LOOK");
        assert_eq!(GoalKind::ReturnToStable.flags().to_string(), "MOVE|LOOK");
        assert_eq!(GoalKind::InteractToggleAble.flags().to_string(), "-");
        assert_eq!(GoalKind::MercenaryAi.flags().to_string(), "-");
        assert_eq!(
            GoalKind::LookPlayerInteract.flags().to_string(),
            "MOVE|LOOK"
        );
    }

    // `lane` : les buts de cible vont au `targetSelector`, les autres au
    // `goalSelector` (`EventHandler.java:143-145` et `:351-355`).
    #[test]
    fn only_the_two_nearest_goals_live_in_the_target_selector() {
        let targets: Vec<GoalKind> = TABLES
            .iter()
            .flat_map(|table| table.rows.iter())
            .filter(|row| row.kind.lane() == Lane::Targets)
            .map(|row| row.kind)
            .collect();
        assert_eq!(
            targets,
            vec![GoalKind::NearestCitizen, GoalKind::NearestMercenary]
        );
    }

    // Chaque ligne de chaque table cite une ligne Java du checkout : aucune source
    // n'est un nom de fichier nu.
    #[test]
    fn every_registration_cites_a_line() {
        for table in TABLES {
            for row in table.rows {
                assert!(
                    row.java.contains(".java:"),
                    "{} : {} sans ligne",
                    table.entity,
                    row.kind.java_class()
                );
                assert!(row.priority >= 0, "{}", row.kind.java_class());
            }
            assert!(table.java.contains(".java:"));
        }
    }

    // La table du citoyen, vue par sélecteur : les cinq lignes sont des buts,
    // aucune n'est une cible.
    #[test]
    fn the_citizen_registers_no_target_goal() {
        assert_eq!(in_lane(CITIZEN.rows, Lane::Targets).count(), 0);
        assert_eq!(in_lane(CITIZEN.rows, Lane::Goals).count(), 5);
        assert_eq!(in_lane(HOSTILE_TARGETS.rows, Lane::Goals).count(), 0);
    }
}
