//! La part d'entité du citoyen : la table [`CITIZEN`] entre dans le sélecteur du mob.
//!
//! Java référence : `EntityCitizen.initTasks` (`core/entity/citizen/EntityCitizen.java:350-355`),
//! qui remplit le `CustomGoalSelector` du citoyen par cinq `addGoal(priority, …)`.
//! Le port ne peut pas remplacer ce sélecteur (`MANQUANT.md` §1), mais une
//! `EntityPart` attachée au type `minecolonies:citizen` ajoute ses buts au sélecteur
//! du jeu au moment où vanilla remplit le sien — même priorité, mêmes drapeaux.
//!
//! **Une ligne de [`CITIZEN`] = un but.** Aucune ligne n'invente de but : le
//! [`TableGoal`] ne porte que le [`GoalKind`] de la ligne, dont les drapeaux et le
//! nom Java sont déjà la déclaration du port. Son comportement n'est pas encore
//! adapté à `mod_api::Goal` : `MANQUANT.md` §3 nomme, pour chacune des cinq
//! lignes, le comportement porté qui devrait tourner, ses faits, et l'identifiant
//! du SDK qui manque pour les lire — il en manque au moins un par ligne, donc
//! `can_use` répond `false` : le but est enregistré, mais il ne prend aucun
//! drapeau et ne vole la place d'aucun but vanilla.

use mod_api::{EntityPart, Goal, GoalContext, GoalFlags, GoalRegistrar};

use super::table::{CITIZEN, GoalKind, Lane, in_lane};

/// Le type d'entité que la mairie fait apparaître (`src/citizen.rs:14`,
/// `data/minecolonies/horizon/entity_type/citizen.json`).
pub const CITIZEN_ENTITY: &str = "minecolonies:citizen";

/// Les buts du citoyen d'un sélecteur, `(priorité, but)` dans l'ordre de
/// `CITIZEN.rows` — la même liste que `in_lane` rend, sans le rang de lecture.
pub fn citizen_goals(lane: Lane) -> Vec<(i32, GoalKind)> {
    in_lane(CITIZEN.rows, lane)
        .map(|(_, row)| (row.priority, row.kind))
        .collect()
}

/// Un but de la table tel que `register_goals` le remet au jeu.
#[derive(Clone, Copy, Debug)]
struct TableGoal {
    kind: GoalKind,
}

impl Goal for TableGoal {
    fn flags(&self) -> GoalFlags {
        self.kind.flags().to_goal_flags()
    }

    fn name(&self) -> &'static str {
        self.kind.java_class()
    }

    /// Le comportement du but n'est pas encore porté dans `mod_api::Goal` :
    /// `MANQUANT.md` §3 porte la mesure, but par but — le comportement
    /// (`entity_ai::avoid::{look,toggle,float}_*`), ses faits, et l'identifiant
    /// du SDK qui les donne ou qui manque. Chacune des cinq lignes attend au
    /// moins un identifiant absent (`Mob.getFluidJumpThreshold`,
    /// `Entity.hadHorizontalCollision` et le `getPath()` de la navigation,
    /// `ColonyConstants.rand`, `AbstractJobGuard.isAsleep`,
    /// `LivingEntity.getVisibilityPercent`). Répondre `true` ferait démarrer un
    /// but sans effet qui réclamerait ses drapeaux et bloquerait les buts
    /// vanilla de la même entité ; `false` garde la table visible sans mentir
    /// sur ce qu'elle fait.
    fn can_use(&mut self, _cx: &mut GoalContext<'_>) -> bool {
        false
    }
}

/// La part du citoyen : à chaque construction d'un `minecolonies:citizen`, la
/// table `CITIZEN` est enregistrée dans le sélecteur de sa `Lane`.
pub struct CitizenPart;

#[mod_api::horizon_part]
impl EntityPart for CitizenPart {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        // `goals.mob()` est le type en construction : un mob d'un autre type ne
        // reçoit rien (le ticket l'exige, et la part ne se branche que sur
        // `minecolonies:citizen`).
        if goals.mob().id() != CITIZEN_ENTITY {
            return;
        }
        for (priority, kind) in citizen_goals(Lane::Goals) {
            goals.add_goal(priority, TableGoal { kind });
        }
        for (priority, kind) in citizen_goals(Lane::Targets) {
            goals.add_target_goal(priority, TableGoal { kind });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::GoalRegistrarBackend;

    /// Un `GoalRegistrar` sans hôte : il retient ce que la part lui remet.
    #[derive(Default)]
    struct Recorder {
        mob: String,
        goals: Vec<(i32, GoalFlags, &'static str)>,
        targets: Vec<(i32, GoalFlags, &'static str)>,
    }

    impl GoalRegistrarBackend for Recorder {
        fn add_goal(&mut self, priority: i32, goal: Box<dyn Goal>) {
            self.goals.push((priority, goal.flags(), goal.name()));
        }

        fn add_target_goal(&mut self, priority: i32, goal: Box<dyn Goal>) {
            self.targets.push((priority, goal.flags(), goal.name()));
        }

        fn mob_id(&self) -> &str {
            &self.mob
        }
    }

    fn register(mob: &str) -> Recorder {
        let mut recorder = Recorder {
            mob: mob.to_owned(),
            ..Recorder::default()
        };
        let mut goals = GoalRegistrar::new(&mut recorder);
        CitizenPart.register_goals(&mut goals);
        recorder
    }

    // `EntityCitizen.java:351-355` : deux buts en `0`, puis `1`, `2`, `3`, tous
    // dans le `goalSelector` ; aucun dans le `targetSelector`.
    #[test]
    fn the_pure_function_reads_the_citizen_table_in_order() {
        let goals = citizen_goals(Lane::Goals);
        assert_eq!(
            goals,
            vec![
                (0, GoalKind::FloatMinecolonies),
                (0, GoalKind::InteractToggleAble),
                (1, GoalKind::LookPlayerInteract),
                (2, GoalKind::LookCitizenInteract),
                (3, GoalKind::LookLiving),
            ]
        );
        assert!(citizen_goals(Lane::Targets).is_empty());
    }

    // La part remet exactement la table : priorité, drapeaux et nom Java de
    // chaque ligne, dans le même ordre.
    #[test]
    fn the_citizen_part_registers_the_five_table_goals() {
        let recorder = register(CITIZEN_ENTITY);
        let expected = citizen_goals(Lane::Goals);
        assert_eq!(recorder.goals.len(), expected.len());
        for ((priority, kind), (got_priority, flags, name)) in
            expected.iter().zip(recorder.goals.iter())
        {
            assert_eq!(priority, got_priority);
            assert_eq!(kind.flags().to_goal_flags(), *flags);
            assert_eq!(kind.java_class(), *name);
        }
        assert!(recorder.targets.is_empty());
    }

    // `goals.mob()` : la part ne rend aucun but à un mob d'un autre type.
    #[test]
    fn another_mob_gets_no_citizen_goals() {
        let recorder = register("minecraft:zombie");
        assert!(recorder.goals.is_empty());
        assert!(recorder.targets.is_empty());
    }
}
