//! `MobAIRegistry` : la table but → priorité → condition, telle que Java
//! l'enregistre, et ce qu'elle donne sur les 36 types.
//!
//! Java reference : `core/entity/mobs/registry/MobAIRegistry.java:46-58` (les neuf
//! `register…` qui composent la table) et `:91-116` (`applyToMob`, l'ordre
//! d'application).
//!
//! **Une priorité Java n'est pas un rang, c'est une clé.** Les buts de monstre
//! passent par le `goalSelector` vanilla, dont la priorité est un entier libre :
//! `0`, `3`, `3`, `5`, `6` — avec un trou en 1, 2 et 4, et deux buts qui
//! partagent `3`. La table ne peut donc pas être « 1..n » comme celles de
//! [`crate::entity_ai::goals`] ; [`ordered`] vérifie seulement qu'elle est
//! croissante, et [`ties`] nomme les deux ex æquo.
//!
//! **Les quatre AI d'état n'ont aucune priorité.** `registerNewStateAI` range
//! toujours `0` dans le champ `priority` (`MobAIRegistry.java:85`) et
//! `applyToMob` ne l'utilise jamais (`:93-99`) : les AI d'état atterrissent sur la
//! machine de l'entité (`mob.getAI()`, un `TickRateStateMachine` à
//! `ENTITY_AI_TICKRATE`), où la priorité est l'ordre d'ajout des transitions. Ce
//! sont donc des **règles d'appartenance**, pas des priorités : [`tasks_for`]
//! répond lesquelles, et `combat.rs` de [`crate::entity_ai`] porte la machine.
//!
//! **Un lancier reçoit deux AI de combat.** `RaiderMeleeAI` s'applique à
//! `!(mob instanceof IArcherMobEntity)` et `RaiderRangedAI` à
//! `mob instanceof IRangedMobEntity` ; or `ISpearmanMobEntity extends
//! IRangedMobEntity` (`api/entity/mobs/ISpearmanMobEntity.java:6`) sans étendre
//! `IArcherMobEntity`. Les deux conditions sont donc vraies pour les deux
//! lanciers amazons (`amazonspearman`, `campamazonspearman`), et leurs transitions
//! se mélangent dans l'ordre d'enregistrement : le corps à corps d'abord
//! (`:54`), l'arc ensuite (`:55`).

use crate::entity_ai::goals::Rule;
use crate::entity_mobs::constants as k;

use super::facts::Subject;

// ---------------------------------------------------------------------------
// 1. Les buts vanilla
// ---------------------------------------------------------------------------

/// Les cinq buts `Goal` que la table enregistre, dans l'ordre du fichier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: the five goals `MobAIRegistry` registers, not the vanilla registry
pub enum MobGoal {
    /// `FloatGoal` (`MobAIRegistry.java:49`) — ne pas se noyer.
    Float,
    /// `EntityAIInteractToggleAble(mob, FENCE_TOGGLE)` (`:50`) — ouvrir une
    /// clôture. Les trois autres bascules (trappe, porte) ne sont pas données aux
    /// monstres : le mercenaire, lui, les a toutes les trois
    /// (`EntityMercenary.java:154`).
    FenceToggle,
    /// `EntityAIBreakDoor` (`:51`) — casser une porte.
    BreakDoor,
    /// `LookAtPlayerGoal(mob, Player.class, MAX_WATCH_DISTANCE)` (`:52`).
    WatchPlayer,
    /// `LookAtPlayerGoal(mob, EntityCitizen.class, MAX_WATCH_DISTANCE)` (`:53`).
    WatchCitizen,
}

impl MobGoal {
    /// Les cinq, dans l'ordre du fichier.
    pub const ALL: [MobGoal; 5] = [
        MobGoal::Float,
        MobGoal::FenceToggle,
        MobGoal::BreakDoor,
        MobGoal::WatchPlayer,
        MobGoal::WatchCitizen,
    ];

    /// Le nom Java de la classe, pour un rapport lisible.
    pub fn java_class(self) -> &'static str {
        match self {
            MobGoal::Float => "FloatGoal",
            MobGoal::FenceToggle => "EntityAIInteractToggleAble",
            MobGoal::BreakDoor => "EntityAIBreakDoor",
            MobGoal::WatchPlayer => "LookAtPlayerGoal",
            MobGoal::WatchCitizen => "LookAtPlayerGoal",
        }
    }

    /// La ligne qui enregistre ce but.
    pub fn source(self) -> &'static str {
        match self {
            MobGoal::Float => "core/entity/mobs/registry/MobAIRegistry.java:49",
            MobGoal::FenceToggle => "core/entity/mobs/registry/MobAIRegistry.java:50",
            MobGoal::BreakDoor => "core/entity/mobs/registry/MobAIRegistry.java:51",
            MobGoal::WatchPlayer => "core/entity/mobs/registry/MobAIRegistry.java:52",
            MobGoal::WatchCitizen => "core/entity/mobs/registry/MobAIRegistry.java:53",
        }
    }

    /// Dans quel sélecteur le but atterrit.
    ///
    /// `registerNewAiTaskForMobs` range dans `mobAiTasks` (`:32`, alimenté à
    /// `:76`), `registerNewAiTargetTaskForMobs` dans `mobAiTargetTasks` (`:33`,
    /// `:132`) : deux listes, et `applyToMob` ajoute **les cibles d'abord**
    /// (`:101-107`) puis les buts (`:109-115`). À priorité égale, l'ordre
    /// d'insertion décide — c'est ce qui met `FenceToggle` avant `BreakDoor`, tous
    /// deux en `3`.
    pub fn selector(self) -> Selector {
        match self {
            MobGoal::FenceToggle | MobGoal::BreakDoor => Selector::Target,
            MobGoal::Float | MobGoal::WatchPlayer | MobGoal::WatchCitizen => Selector::Goal,
        }
    }

    /// La condition d'application écrite dans `setupMobAiTasks`.
    pub fn applies(self, subject: &Subject) -> bool {
        match self {
            // `mob -> !(mob instanceof AbstractDrownedEntityPirateRaider)` (`:49`) :
            // les pirates noyés **de raid** nagent déjà, un `FloatGoal` les gênerait.
            // Les trois pirates noyés de camp, eux, le reçoivent : ce sont d'autres
            // classes (`AbstractDrownedEntityPirate`), et c'est cette asymétrie que
            // mesure `tests::only_the_drowned_raiders_skip_float`.
            MobGoal::Float => !(subject.is_raider() && subject.kind.stock.drowned()),
            // Aucune condition : la surcharge à trois arguments prend
            // `mob -> true` (`IMobAIRegistry.java`, les trois `register…` sans
            // prédicat).
            MobGoal::FenceToggle | MobGoal::BreakDoor | MobGoal::WatchPlayer
            | MobGoal::WatchCitizen => true,
        }
    }
}

/// Les deux sélecteurs vanilla qu'utilise `applyToMob`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: `applyToMob` touches exactly these two
pub enum Selector {
    /// `mob.goalSelector` (`MobAIRegistry.java:111`, `:113`).
    Goal,
    /// `mob.targetSelector`, rempli le premier (`:105`).
    Target,
}

/// Une ligne de la table : priorité, but, sélecteur, source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registration {
    /// La clé du `Multimap<Integer, Goal>`.
    pub priority: u32,
    /// Le but.
    pub goal: MobGoal,
}

/// Les cinq inscriptions, dans l'ordre du fichier — qui est aussi l'ordre
/// d'insertion à l'intérieur de `mobAiTasks` et de `mobAiTargetTasks`.
pub const REGISTRY: [Registration; 5] = [
    Registration {
        priority: 0,
        goal: MobGoal::Float,
    },
    Registration {
        priority: 3,
        goal: MobGoal::FenceToggle,
    },
    Registration {
        priority: 3,
        goal: MobGoal::BreakDoor,
    },
    Registration {
        priority: 5,
        goal: MobGoal::WatchPlayer,
    },
    Registration {
        priority: 6,
        goal: MobGoal::WatchCitizen,
    },
];

/// Vrai si la table est en ordre croissant de priorité : c'est tout ce qu'on peut
/// exiger d'une liste qui saute de `0` à `3` et répète `3`.
pub fn ordered(table: &[Registration]) -> bool {
    table
        .windows(2)
        .all(|pair| pair[0].priority <= pair[1].priority)
}

/// Les paires d'indices qui partagent une priorité.
pub fn ties(table: &[Registration]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for i in 0..table.len() {
        for j in (i + 1)..table.len() {
            if table[i].priority == table[j].priority {
                out.push((i, j));
            }
        }
    }
    out
}

/// La priorité de `MAX_WATCH_DISTANCE` : ce n'est pas une priorité, c'est la
/// portée des deux `LookAtPlayerGoal`, et elle vaut **8.0** blocs
/// (`RaiderConstants.java:73`, déjà dans [`crate::entity_mobs::constants`]).
pub fn watch_distance() -> f64 {
    k::MAX_WATCH_DISTANCE.v()
}

// ---------------------------------------------------------------------------
// 2. Les quatre AI d'état
// ---------------------------------------------------------------------------

/// Les quatre `IStateAI` que la table accroche à la machine de l'entité.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: the four `registerNewStateAI` calls
pub enum StateTask {
    /// `RaiderMeleeAI` (`MobAIRegistry.java:54`).
    Melee,
    /// `RaiderRangedAI` (`:55`).
    Ranged,
    /// `RaiderWalkAI` (`:56`).
    Walk,
    /// `CampWalkAI` (`:57`).
    CampWalk,
}

impl StateTask {
    /// Les quatre, dans l'ordre d'enregistrement — l'ordre qui départage les
    /// transitions de même tique sur la machine.
    pub const ALL: [StateTask; 4] = [
        StateTask::Melee,
        StateTask::Ranged,
        StateTask::Walk,
        StateTask::CampWalk,
    ];

    /// La ligne qui l'enregistre, et sa condition.
    pub fn source(self) -> &'static str {
        match self {
            StateTask::Melee => "core/entity/mobs/registry/MobAIRegistry.java:54",
            StateTask::Ranged => "core/entity/mobs/registry/MobAIRegistry.java:55",
            StateTask::Walk => "core/entity/mobs/registry/MobAIRegistry.java:56",
            StateTask::CampWalk => "core/entity/mobs/registry/MobAIRegistry.java:57",
        }
    }

    /// La classe Java de l'AI.
    pub fn java_class(self) -> &'static str {
        match self {
            StateTask::Melee => "RaiderMeleeAI",
            StateTask::Ranged => "RaiderRangedAI",
            StateTask::Walk => "RaiderWalkAI",
            StateTask::CampWalk => "CampWalkAI",
        }
    }

    /// La tique de la seule transition que l'AI ajoute à `NO_TARGET` — `None` pour
    /// les deux AI de combat, qui n'ajoutent rien à `NO_TARGET` elles-mêmes.
    ///
    /// `RaiderMeleeAI` et `RaiderRangedAI` ne définissent aucun `TickingTransition` :
    /// elles héritent des quatre de `TargetAI`/`AttackMoveAI` (`TargetAI.java:44-46`,
    /// `AttackMoveAI.java:45-47`), déjà portées par
    /// [`crate::entity_ai::goals::COMBAT_TABLE`].
    pub fn walk_tick(self) -> Option<u32> {
        match self {
            StateTask::Walk => Some(super::facts::RAIDER_WALK_TICK.v() as u32),
            StateTask::CampWalk => Some(super::facts::CAMP_WALK_TICK.v() as u32),
            StateTask::Melee | StateTask::Ranged => None,
        }
    }
}

/// Les AI d'état qu'un type reçoit, dans l'ordre d'enregistrement.
///
/// Une seule décision, quatre conditions : c'est [`Subject`] qui répond.
pub fn tasks_for(subject: &Subject) -> Vec<StateTask> {
    let mut out = Vec::new();
    for task in StateTask::ALL {
        let applies = match task {
            StateTask::Melee => subject.melee(),
            StateTask::Ranged => subject.ranged(),
            StateTask::Walk => subject.is_raider(),
            StateTask::CampWalk => !subject.is_raider(),
        };
        if applies {
            out.push(task);
        }
    }
    out
}

/// Les buts vanilla qu'un type reçoit, avec leur priorité, triés par priorité puis
/// par ordre d'insertion.
pub fn goals_for(subject: &Subject) -> Vec<(u32, MobGoal)> {
    let mut out: Vec<(u32, MobGoal)> = REGISTRY
        .iter()
        .filter(|reg| reg.goal.applies(subject))
        .map(|reg| (reg.priority, reg.goal))
        .collect();
    // `applyToMob` ajoute les cibles d'abord puis les buts ; à priorité égale, le
    // tri stable conserve donc `FenceToggle` avant `BreakDoor` (`:50` avant `:51`).
    out.sort_by_key(|(priority, goal)| (*priority, goal.selector() == Selector::Goal));
    out
}

// ---------------------------------------------------------------------------
// 3. Les tables de transition des deux AI de marche, au format de `entity_ai`
// ---------------------------------------------------------------------------

/// L'état de la machine d'un raider : les deux états de `CombatAIStates` que les
/// AI de marche et de combat partagent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: `CombatAIStates` has more states, but only these two carry rules here
pub enum AttackState {
    /// `CombatAIStates.NO_TARGET` — la machine d'un monstre démarre là
    /// (`AbstractEntityMinecoloniesMonster.java:81`).
    NoTarget,
    /// `CombatAIStates.ATTACKING`.
    Attacking,
}

/// `RaiderWalkAI` : **une** seule transition, donc pas une machine (voir la
/// doctrine de [`crate::entity_ai::mod`]) — la table existe pour que `tests.rs`
/// vérifie la tique et la condition contre la source.
pub const RAIDER_WALK_TABLE: [Rule<AttackState>; 1] = [Rule {
    priority: 1,
    goal: AttackState::NoTarget,
    rule: "walk",
    when: "sans cible, vers un waypoint puis vers un bâtiment",
    tick_rate: super::facts::RAIDER_WALK_TICK.v() as u32,
    java: "core/entity/mobs/aitasks/RaiderWalkAI.java:51",
}];

/// `CampWalkAI` : une transition, toutes les 600 tiques de jeu.
pub const CAMP_WALK_TABLE: [Rule<AttackState>; 1] = [Rule {
    priority: 1,
    goal: AttackState::NoTarget,
    rule: "walk",
    when: "sans cible, dans la boîte de 21x11x21 autour du point de spawn",
    tick_rate: super::facts::CAMP_WALK_TICK.v() as u32,
    java: "core/entity/mobs/aitasks/CampWalkAI.java:40",
}];
