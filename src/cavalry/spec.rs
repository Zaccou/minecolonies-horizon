//! Les nombres du cheval de cavalerie, chacun avec sa ligne, et les formules pures
//! qui en sortent.
//!
//! Java référence : `core/entity/other/cavalry/CavalryHorseEntity.java` (1 182
//! lignes, une classe) pour tout ce qui porte un `CavalryHorseEntity.java`, plus
//! les quatre fichiers qui lisent la bête : `core/entity/ai/cavalry/
//! ReturnToStableGoal.java`, `CavalryStrollGoal.java`, `core/entity/ai/workers/
//! guard/EntityAICavalry.java` et `core/colony/AnimalData.java`.
//!
//! **Aucune de ces valeurs n'est recalculée ailleurs.** Deux d'entre elles étaient
//! déjà portées avant ce module et sont **réutilisées**, pas recopiées :
//! [`COMBAT_READINESS_THRESHOLD`] (`crate::ai_work_10::stablemaster`) et
//! [`MOUNT_DAMAGE_SPLIT`] (`crate::jobs::kinds::militaire`). Le test
//! `the_two_values_ported_before_this_module_are_reused_not_recopied` le constate.
//!
//! Ce fichier ne connaît ni entité, ni niveau, ni horloge : ce sont des nombres et
//! des fonctions de nombres.

use crate::ai::facts::Pos;

// ---------------------------------------------------------------------------
// 1. La boîte, le siège, et le pas
// ---------------------------------------------------------------------------

/// `SLIM_W` : la largeur volontairement étroite, pour qu'un cheval passe là où un
/// cheval vanilla ne passe pas (`CavalryHorseEntity.java:93`, lu par
/// `EntityInitializer.java:151`).
pub const SLIM_W: f32 = 0.70;

/// `BASE_H` : la hauteur de base, celle d'un cheval vanilla
/// (`CavalryHorseEntity.java:94`, lu par `EntityInitializer.java:151`).
pub const BASE_H: f32 = 1.6;

/// `SEATING_OFFSET` : de combien le siège descend sous l'origine du passager
/// (`CavalryHorseEntity.java:99`, appliqué par `getPassengersRidingOffset`,
/// `:444-451`).
pub const SEATING_OFFSET: f64 = 0.40;

/// `setMaxUpStep(1.1F)` : la marche que la bête monte (`:161`), reposée à la
/// conversion (`:720`).
pub const MAX_UP_STEP: f32 = 1.1;

/// `getPassengersRidingOffset` (`:444-451`) : `super.getPassengersRidingOffset()` moins
/// [`SEATING_OFFSET`].
///
/// `vanilla` est la valeur de la super-classe, que ce fichier ne calcule pas — elle
/// vient du modèle du cheval et n'est pas dans ce dépôt.
pub fn riding_offset(vanilla: f64) -> f64 {
    vanilla - SEATING_OFFSET
}

// ---------------------------------------------------------------------------
// 2. Le compte à rebours de combat (la « préparation »)
// ---------------------------------------------------------------------------

pub use crate::ai_work_10::stablemaster::COMBAT_READINESS_THRESHOLD;

/// `JobCavalry.MOUNT_DAMAGE_SPLIT` : un cinquième de chaque coup porté au cavalier
/// retombe sur sa bête (`JobCavalry.java:36`, lu par `EntityCitizen.java:1372`).
///
/// **Déjà portée** par `crate::jobs::kinds::militaire` (`:181-183`) : réutilisée
/// telle quelle, pour que les deux moitiés du partage (`JobCavalry` d'un côté, la
/// bête de l'autre) ne puissent pas diverger.
pub use crate::jobs::kinds::militaire::MOUNT_DAMAGE_SPLIT;

/// `COMBAT_READINESS_THRESHOLD` est `.66f` (`CavalryHorseEntity.java:107`) : une
/// bête est prête quand son compte à rebours est **inférieur ou égal** à
/// `maxHealth * .66` (`:970-975`, comparé par `crate::ai_work_10::stablemaster`).
///
/// Le seuil en valeur absolue, pour une santé maximale donnée.
pub fn readiness_threshold(max_health: f32) -> f32 {
    max_health * COMBAT_READINESS_THRESHOLD
}

/// Le compte à rebours d'une bête fraîche : `animalData.setCombatCooldown((float)
/// maxHealth)` (`:752`), c'est-à-dire **prête à `.66` près, donc pas prête**.
pub fn fresh_cooldown(max_health: f32) -> f32 {
    max_health
}

/// `AnimalData.setCombatCooldown` (`AnimalData.java:404-408`) : le compte à rebours
/// est **borné des deux côtés**, `[0, maxHealth]`. Java l'écrit par
/// `newCooldown = Math.min(newCooldown, maxHealth); combatCooldown = Math.max(0f,
/// newCooldown);` — un dégât ne peut donc pas rendre une bête *plus que* non prête,
/// et une récupération ne peut pas la rendre négative.
pub fn clamp_cooldown(value: f32, max_health: f32) -> f32 {
    value.min(max_health).max(0.0)
}

/// `prepareForCombat(combatReadiness)` (`:957-962`) : le compte à rebours baisse de
/// **la valeur absolue** de ce qu'on lui passe, donc une récupération négative
/// *prépare* au lieu de défaire.
///
/// Le passage par `setCombatCooldown` borne à zéro (`AnimalData.java:404-408`).
/// Le *montant* de récupération n'est pas ici : c'est
/// `crate::ai_work_10::stablemaster::combat_recovery` (`EntityAIWorkStablemaster.java:486`).
pub fn prepared_cooldown(cooldown: f32, combat_readiness: f32, max_health: f32) -> f32 {
    clamp_cooldown(cooldown - combat_readiness.abs(), max_health)
}

/// `isReadyForCombat` (`:970-975`), avec la garde de `:972` : **pas de données
/// d'animal, pas prêt**.
pub fn ready_for_combat(has_animal_data: bool, cooldown: f32, max_health: f32) -> bool {
    has_animal_data && cooldown <= readiness_threshold(max_health)
}

/// La jauge dessinée par `CavalryOverlayLayer.java:48-53` : `1 - cooldown /
/// max(0.001, threshold)`, borné `[0, 1]`.
///
/// C'est une lecture d'affichage, pas une règle de jeu — mais c'est la seule chose
/// que Java fait de la proximité au seuil, et le test
/// `the_overlay_shows_five_segments_of_readiness` la garde.
pub fn readiness(cooldown: f32, max_health: f32) -> f32 {
    let threshold = readiness_threshold(max_health);
    let cooldown = cooldown.max(0.0);
    (1.0 - cooldown / threshold.max(0.001)).clamp(0.0, 1.0)
}

/// Le nombre de segments de l'overlay : `floor(readiness * 5 + 0.0001)`, borné
/// `[0, 5]` (`CavalryOverlayLayer.java:51-53`).
pub fn readiness_segments(cooldown: f32, max_health: f32) -> u8 {
    let segments = (readiness(cooldown, max_health) * 5.0 + 0.0001).floor();
    segments.clamp(0.0, 5.0) as u8
}

// ---------------------------------------------------------------------------
// 3. Les dégâts
// ---------------------------------------------------------------------------

/// `cooldownImpact = .40f` (`:860`) : la part de chaque dégât encaissé qui entre
/// dans le compte à rebours de combat. Une bête qui se bat se fatigue.
pub const COOLDOWN_IMPACT: f32 = 0.40;

/// Un creeper qui explose fait `.30f` fois moins de dégâts qu'une explosion
/// ordinaire (`:862-865`).
pub const CREEPER_EXPLOSION_FACTOR: f32 = 0.30;

/// `CAVALRY_RANGED_DAMAGE_VULNERABILITY` (`GuardConstants.java:143`, lu par
/// `CavalryHorseEntity.java:872-876`) : **une bête encaisse 1,2 fois un tir**.
pub const CAVALRY_RANGED_DAMAGE_VULNERABILITY: f32 = 1.20;

/// `CAVALRY_CORNER_PENALTY` (`GuardConstants.java:149`, lu par
/// `configureMountedPathing`, `:170`) : le virage coûte 0,3 sur le chemin monté.
pub const CAVALRY_CORNER_PENALTY: f32 = 0.3;

/// `EntityCitizen.handleDamagePerformed` (`EntityCitizen.java:1358`) : le coup que
/// le cavalier encaisse est plafonné à `maxHealth * 0.2` **avant** le partage, donc
/// un coup énorme ne tue pas la monture.
pub const RIDER_DAMAGE_CAP: f32 = 0.2;

/// Ce qu'un coup lit sur sa source, sans que ce fichier sache ce qu'est une
/// `DamageSource`.
///
/// Java teste trois choses (`:862-876`) et une quatrième est testée par
/// `EntityCitizen` (`JobCavalry.java:114-139`, le bouclier) : l'appartenance aux
/// tags `IS_EXPLOSION` et `IS_PROJECTILE`, l'identité de la cause, et le tag maison
/// `STUCK_DAMAGE`.
///
/// **Pourquoi des booléens et pas une énumération.** Les trois tests ne sont pas
/// exclusifs dans le Java (rien n'interdit à une source d'être à la fois explosion
/// et projectile), et l'**ordre** des multiplications est ce que les dégâts valent.
/// Une énumération refermerait les deux ensemble. L'appelant pose donc les quatre
/// réponses que Java pose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Blow {
    /// `damageSource.is(DamageTypeTags.IS_EXPLOSION)` (`:862`).
    pub explosion: bool,
    /// `damageSource.getEntity() instanceof Creeper` (`:862`) — testé **dans** la
    /// même condition que `explosion`, donc sans effet si `explosion` est faux.
    pub creeper: bool,
    /// `damageSource.is(DamageSourceKeys.STUCK_DAMAGE)` (`:867`,
    /// `DamageSourceKeys.java:12`).
    pub stuck: bool,
    /// `damageSource.is(DamageTypeTags.IS_PROJECTILE)` (`:872`).
    pub projectile: bool,
}

impl Blow {
    /// Un coup de mêlée ordinaire : aucun des quatre tags.
    pub const fn melee() -> Blow {
        Blow {
            explosion: false,
            creeper: false,
            stuck: false,
            projectile: false,
        }
    }

    /// `damageAmount = super.hurt(damageSource, damageAmount)` (`:862-893`) : les
    /// trois facteurs, dans l'ordre du Java.
    ///
    /// Un creeper divise par `.30f` (`:864`), un dégât d'enlisement est **annulé**
    /// (`:869`, `*= 0.0f`), un projectile multiplie par 1,2 (`:875`). L'annulation
    /// vient après la division du creeper : elle annule les deux, ce que l'ordre
    /// garantit et que le test `a_stuck_blow_is_cancelled_whatever_else_it_is`
    /// constate.
    pub fn after_tags(self, amount: f32) -> f32 {
        let mut damage = amount;
        if self.explosion && self.creeper {
            damage *= CREEPER_EXPLOSION_FACTOR;
        }
        if self.stuck {
            damage *= 0.0;
        }
        if self.projectile {
            damage *= CAVALRY_RANGED_DAMAGE_VULNERABILITY;
        }
        damage
    }

    /// `MOUNT_ARMOR` (`ResearchConstants.java:143`) : `damage = damage * (1.0f -
    /// mountArmorBonus)`, **seulement si le bonus est positif** (`:878-885`).
    ///
    /// Un bonus de 1 annule tout dégât, un bonus négatif ne rend rien (Java le
    /// laisse passer sans le tester), ce que le test
    /// `a_negative_armour_research_is_not_applied` épingle.
    pub fn after_mount_armour(damage: f32, mount_armour_bonus: f32) -> f32 {
        if mount_armour_bonus > 0.0 {
            damage * (1.0 - mount_armour_bonus)
        } else {
            damage
        }
    }
}

// ---------------------------------------------------------------------------
// 4. La conversion d'un cheval vanilla (`createFromVanilla`, :660-756)
// ---------------------------------------------------------------------------

/// `healthAttr.getBaseValue() * 1.25D`, ou **30,0** si l'attribut manque
/// (`:681-683`).
pub fn converted_max_health(base: Option<f32>) -> f64 {
    match base {
        Some(base) => f64::from(base) * 1.25,
        None => 30.0,
    }
}

/// `speedAttr.getBaseValue() * 1.25`, ou **0,25** si l'attribut manque
/// (`:685`).
pub fn converted_movement_speed(base: Option<f64>) -> f64 {
    match base {
        Some(base) => base * 1.25,
        None => 0.25,
    }
}

/// `jumpAttr.getBaseValue() * 1.25` **non** : le Java écrit `jumpAttr != null ?
/// 0.7D : 0.7D` (`:686`), deux branches identiques. La force de saut d'une bête
/// convertie est donc **toujours 0,7**, et l'attribut est lu puis jeté.
///
/// C'est une coquille du Java, recopiée telle quelle : un port qui appliquerait
/// 1,25 comme ses deux voisins changerait le saut de **toutes** les montures. Le
/// test `the_jump_strength_is_always_point_seven_because_java_says_so` la garde, et
/// `RAPPORT.md` la nomme.
pub const CONVERTED_JUMP_STRENGTH: f64 = 0.7;

// ---------------------------------------------------------------------------
// 5. Les délais, qui portent chacun leur ligne
// ---------------------------------------------------------------------------

/// `RESERVATION_EXPIRATION_LIMIT` (`:132`) : le nombre de ticks pendant lesquels
/// une réservation tient **sans être rafraîchie**.
///
/// Le compteur part de 0 à la réservation et s'incrémente à chaque tick
/// (`:517-528`) ; la levée se fait quand il **dépasse** la limite
/// (`reservationExpiration > RESERVATION_EXPIRATION_LIMIT`), donc au **202ᵉ** tick
/// et pas au 201ᵉ : à la fin du 201ᵉ le compteur vaut 201, et c'est l'entrée du
/// 202ᵉ qui le voit au-dessus.
pub const RESERVATION_EXPIRATION_LIMIT: u32 = 200;

/// `hadHorizontalCollission` (`:1010-1013`) : une collision horizontale compte
/// pendant **moins de dix** ticks.
pub const COLLISION_WINDOW: i64 = 10;

/// `ReturnToStableGoal.LINGER_AFTER_DISMOUNT` (`ReturnToStableGoal.java:47`) : le
/// cheval attend **6 000 ticks** après une descente avant de rentrer à l'écurie —
/// 5 minutes de jeu.
pub const LINGER_AFTER_DISMOUNT: i64 = 6000;

/// `ReturnToStableGoal.startDistance` (`CavalryHorseEntity.java:191`, argué `20.0`)
/// : au-delà de vingt blocs de l'écurie, le cheval rentre.
pub const RETURN_START_DISTANCE: f64 = 20.0;

/// `ReturnToStableGoal.PATH_REFRESH_TICK_RATE` (`:27`) : le chemin est recalculé
/// toutes les dix ticks.
pub const PATH_REFRESH_TICK_RATE: u32 = 10;

/// `ReturnToStableGoal.LOOKUP_TICK_RATE` (`:32`) : l'écurie et le box sont
/// cherchés toutes les vingt ticks.
pub const LOOKUP_TICK_RATE: u32 = 20;

/// `CavalryHorseEntity.LOG_COOLDOWN_INTERVAL` (`:104`) : le journal des buts
/// actifs ne parle qu'une fois toutes les deux cents ticks (`:624-632`).
///
/// **Java ne l'appelle jamais** : `logActiveGoals` (`:624-651`) n'a aucun
/// appelant dans l'arbre (mesuré, `grep -rn logActiveGoals`). Le port garde la
/// porte et le dit.
pub const LOG_COOLDOWN_INTERVAL: u32 = 200;

// ---------------------------------------------------------------------------
// 6. La marche et le regard du cavalier monté
// ---------------------------------------------------------------------------

/// `CLIMB_LOOKAHEAD_NODES` (`:148`) : les huit nœuds suivants sont regardés pour
/// trouver une échelle (`:590-617`).
pub const CLIMB_LOOKAHEAD_NODES: usize = 8;

/// `LOOK_AT_HORIZONTAL_EPSILON` (`:149`) : en dessous de ce carré de distance
/// horizontale, le nœud est considéré vertical et ne tourne pas la tête
/// (`:557-558`).
pub const LOOK_AT_HORIZONTAL_EPSILON: f64 = 0.04;

/// `RIDER_ALIGN_MAX_STEP_DEGREES` (`:150`) : le cavalier ne tourne que de douze
/// degrés par tick vers le cap du cheval (`:538-541`).
pub const RIDER_ALIGN_MAX_STEP_DEGREES: f32 = 12.0;

/// `LookHandler.setLookAtCooldown(40)` (`:563`).
pub const LOOK_AT_COOLDOWN: u32 = 40;

/// `Mth.wrapDegrees` (vanilla, lu par `approachYaw`, `:583`) : ramène un écart
/// d'angle dans `[-180, 180)`.
///
/// `float f = degrees % 360.0F; if (f >= 180.0F) f -= 360.0F; if (f < -180.0F)
/// f += 360.0F; return f;` — la source vanilla n'est pas dans ce dépôt, la
/// définition est recopiée pour que la borne soit testable.
pub fn wrap_degrees(degrees: f32) -> f32 {
    let mut wrapped = degrees % 360.0;
    if wrapped >= 180.0 {
        wrapped -= 360.0;
    }
    if wrapped < -180.0 {
        wrapped += 360.0;
    }
    wrapped
}

/// `approachYaw(cavunit.getYRot(), horseYaw, RIDER_ALIGN_MAX_STEP_DEGREES)`
/// (`:581-585`) : le cap du cavalier se rapproche de celui du cheval, **au plus
/// de douze degrés par tick**, ce qui est ce qui empêche la tête de tourner
/// instantanément quand le cheval fait un écart.
pub fn approach_yaw(current_yaw: f32, target_yaw: f32, max_step: f32) -> f32 {
    let delta = wrap_degrees(target_yaw - current_yaw);
    current_yaw + delta.clamp(-max_step, max_step)
}

// ---------------------------------------------------------------------------
// 7. Les deux options de chemin, qui se contredisent
// ---------------------------------------------------------------------------

/// Les options de chemin d'un cheval de cavalerie, telles que les deux endroits du
/// Java les posent.
///
/// **Deux endroits, et deux valeurs différentes pour les mêmes portes.**
/// `createNavigation` (`:470-485`) pose celle du navigateur de la bête :
/// `enterDoors(false)`, `enterGates(false)`. `configureMountedPathing`
/// (`:166-171`), appelé par `MinecoloniesAdvancedPathNavigate.getOptionsForPathJob`
/// (`:362-382`) sur une **copie** de ces options, pose `enterGates(true)` et
/// `enterDoors(false)`.
///
/// Ce n'est donc pas une contradiction à trancher : le cheval seul ne passe pas
/// les portes, et un cavalier monté les passe — parce que la copie du métier, pas
/// le navigateur, décide du chemin monté. Les deux valeurs sont portées, et le test
/// `the_mounted_path_opens_gates_where_the_horse_s_own_navigation_does_not` le
/// constate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathingProfile {
    /// `PathingOptions.setEnterGates` : passer les portes de clôture.
    pub enter_gates: bool,
    /// `PathingOptions.setEnterDoors` : passer les portes de maison.
    pub enter_doors: bool,
    /// `PathingOptions.setCanOpenDoors` : ouvrir une porte.
    pub can_open_doors: bool,
    /// `PathingOptions.withDropCost(1D)`.
    pub drop_cost: f64,
    /// `PathingOptions.withJumpCost(1D)`.
    pub jump_cost: f64,
    /// `PathingOptions.setPassDanger` : traverser un danger.
    pub pass_danger: bool,
    /// `PathingOptions.setCanSwim`.
    pub can_swim: bool,
    /// `PathingOptions.setCanClimbAdvanced` : grimper une échelle en cheminant.
    pub can_climb_advanced: bool,
    /// `MinecoloniesAdvancedPathNavigate.setCanFloat(true)`.
    pub can_float: bool,
    /// `PathingOptions.setTurnPenalty` : `None` quand la ligne qui le pose n'existe
    /// pas, c'est-à-dire pour le navigateur de la bête — qui ne le pose pas.
    pub turn_penalty: Option<f32>,
}

impl PathingProfile {
    /// Les options de `createNavigation` (`:470-485`), dans l'ordre des appels.
    pub const fn navigation() -> PathingProfile {
        PathingProfile {
            enter_gates: false,
            enter_doors: false,
            can_open_doors: false,
            drop_cost: 1.0,
            jump_cost: 1.0,
            pass_danger: false,
            can_swim: true,
            can_climb_advanced: false,
            can_float: true,
            turn_penalty: None,
        }
    }

    /// `configureMountedPathing(options)` (`:166-171`) : la copie des options du
    /// véhicule, avec trois champs posés. Les autres champs sont **gardés** —
    /// `MinecoloniesAdvancedPathNavigate` fait `importFrom` avant d'appeler, donc
    /// un champ que cette méthode ne touche pas reste celui du cheval.
    pub const fn mounted(self) -> PathingProfile {
        PathingProfile {
            enter_gates: true,
            enter_doors: false,
            turn_penalty: Some(CAVALRY_CORNER_PENALTY),
            ..self
        }
    }
}

// ---------------------------------------------------------------------------
// 8. La recherche d'une monture (`EntityAICavalry`)
// ---------------------------------------------------------------------------

/// `HORSE_SEARCH_RADIUS` (`EntityAICavalry.java:57`) : cinquante blocs
/// horizontalement, vingt verticalement (`:356`, `inflate(50, 20, 50)`).
pub const HORSE_SEARCH_RADIUS: f64 = 50.0;

/// La hauteur de la boîte de recherche, `inflate`'s second argument
/// (`EntityAICavalry.java:356`).
pub const HORSE_SEARCH_HEIGHT: f64 = 20.0;

/// `GUARD_MOUNT_INTERVAL` (`EntityAICavalry.java:52`) : le cavalier cherche une
/// monture toutes les cinquante ticks.
pub const GUARD_MOUNT_INTERVAL: u32 = 50;

/// `setDelay(200)` quand aucune monture n'est trouvée après un passage à
/// l'écurie (`EntityAICavalry.java:212`).
pub const NO_HORSE_DELAY: u32 = 200;

// ---------------------------------------------------------------------------
// 9. Les clés de sauvegarde et les recherches
// ---------------------------------------------------------------------------

/// `MOUNT_HEALTH_RESEARCH_MODIFIER` (`CavalryHorseEntity.java:112`) : le **nom**
/// du modificateur d'attribut que la recherche de santé de monture pose et que
/// `needsHealthTraining` cherche (`:779`, `:810`).
///
/// C'est une chaîne libre en 1.20.1 (`AttributeModifier` prend un `String`) ; le
/// SDK, lui, ne connaît que des [`mod_api::AttributeModifier`] identifiés par un
/// `Identifier` — voir `MANQUANT.md` M-3.
pub const MOUNT_HEALTH_RESEARCH_MODIFIER: &str = "minecolonies.mount_health_research";

/// `ResearchConstants.MOUNT_HEALTH` (`ResearchConstants.java:142`, lu par
/// `:775`, `:806`).
pub const MOUNT_HEALTH: &str = "minecolonies:effects/mounthealth";

/// `ResearchConstants.MOUNT_ARMOR` (`ResearchConstants.java:143`, lu par `:880`).
pub const MOUNT_ARMOR: &str = "minecolonies:effects/mountarmor";

/// `NbtTagConstants.TAG_COLONY_ID` (`NbtTagConstants.java:61`) : écrit
/// `:906`, lu `:930-933`.
pub const TAG_COLONY_ID: &str = "colony";

/// `NbtTagConstants.TAG_MANAGED_ANIMALID` (`NbtTagConstants.java:777`) : écrit
/// `:909`, lu `:935-938`.
pub const TAG_MANAGED_ANIMALID: &str = "animalid";

/// `NbtTagConstants.TAG_OWNER` (`NbtTagConstants.java:284`), écrit par
/// `AnimalData.serializeNBT` (`AnimalData.java:157-160`), lu `:185`.
///
/// **Réutilisée** de `crate::manager_03::animal::KEY_OWNER`, qui a déjà porté les
/// dix clés d'`AnimalData` : les redéclarer ici aurait fait deux noms pour un tag,
/// et un renommage dans un seul des deux modules aurait suffi à rendre une bête
/// illisible.
pub use crate::manager_03::animal::{
    Uuid, KEY_COMBAT_COOLDOWN, KEY_HOME, KEY_MAX_HEALTH, KEY_OWNER, KEY_POS,
};

/// `NbtTagConstants.TAG_COMBAT_COOLDOWN` (`NbtTagConstants.java:778`), écrit
/// `AnimalData.java:154`, lu `:183` — voir [`KEY_COMBAT_COOLDOWN`], déjà portée.
pub const TAG_COMBAT_COOLDOWN: &str = KEY_COMBAT_COOLDOWN;

/// `NbtTagConstants.TAG_MAX_HEALTH` (`NbtTagConstants.java:779`), écrit
/// `AnimalData.java:153`, lu `:182` — voir [`KEY_MAX_HEALTH`].
pub const TAG_MAX_HEALTH: &str = KEY_MAX_HEALTH;

/// `NbtTagConstants.TAG_ANIMALHOME` (`NbtTagConstants.java:776`), écrit
/// `AnimalData.java:152`, lu `:175-180` — voir [`KEY_HOME`].
pub const TAG_ANIMALHOME: &str = KEY_HOME;

/// `NbtTagConstants.TAG_OWNER` (`NbtTagConstants.java:284`) — voir [`KEY_OWNER`].
pub const TAG_OWNER: &str = KEY_OWNER;

/// `ModEntities.CAVALRY_HORSE` : le nom sous lequel le type est enregistré
/// (`EntityInitializer.java:147`).
pub const ENTITY_NAME: &str = "cavalry_horse";

/// `CitizenConstants.TICKS_20` (`CitizenConstants.java:104`, lu par `aiStep`,
/// `:252`) : la cadence à laquelle le client relit ses données d'animal.
pub const TICKS_20: i32 = 20;

/// `CitizenConstants.OFFSET_TICK_MULTIPLIER` (`CitizenConstants.java:109`) : le
/// décalage par identifiant d'animal, dans `getOffsetTicks`
/// (`IManagedAnimal.java:52-55`).
pub const OFFSET_TICK_MULTIPLIER: i32 = 7;

// ---------------------------------------------------------------------------
// 10. Un point de la carte du monde, celui que `createFromVanilla` recopie
// ---------------------------------------------------------------------------

/// La position d'une écurie, quand elle est connue. Java la garde en `BlockPos`
/// (`AnimalData.java:70`, `:152`) et la compare à `BlockPos.ZERO` pour dire
/// « pas d'écurie » (`:175-180`).
pub fn home_none() -> Pos {
    Pos::new(0, 0, 0)
}

/// Le carré de la distance du cheval à sa maison.
///
/// `ReturnToStableGoal.canUse` (`ReturnToStableGoal.java:149`) mesure
/// `distanceToSqr(building.getX() + 0.5, getY() + 0.5, getZ() + 0.5)`, c'est-à-dire
/// au **centre** du bloc, et compare à `20² = 400`. Le demi-bloc est dans la
/// formule : au sol, la différence avec `Pos::dist_sqr` vaut 0,25 + 0,25 en
/// horizontal, ce qui ne change la réponse que sur une frontière exacte. Le port
/// garde le demi-bloc pour que la frontière tombe où Java la met.
pub fn distance_to_centre_sqr(horse: Pos, building: Pos) -> f64 {
    let dx = f64::from(horse.x) - (f64::from(building.x) + 0.5);
    let dy = f64::from(horse.y) - (f64::from(building.y) + 0.5);
    let dz = f64::from(horse.z) - (f64::from(building.z) + 0.5);
    dx * dx + dy * dy + dz * dz
}
