//! Ce que le raider change dans le combat : à quelle distance il frappe, à quelle
//! vitesse il approche, tous les combien il tire, et ce que la difficulté
//! débloque.
//!
//! Java reference : `core/entity/mobs/aitasks/RaiderMeleeAI.java` (97 lignes) et
//! `RaiderRangedAI.java` (209). Les deux étendent `AttackMoveAI` (`:30` et `:33`),
//! donc **la machine de combat est la même que celle des gardes** et n'est pas
//! rejouée ici : elle est dans [`crate::entity_ai::combat::machine`], construite
//! depuis `COMBAT_TABLE` (`TargetAI.java:44-46`, `AttackMoveAI.java:45-47`). Ce
//! module ne porte que les **six crochets** que les deux sous-classes redéfinissent,
//! et [`fill`] les écrit dans les faits que cette machine lit déjà.
//!
//! **Deux crochets changent tout, et ce sont les mêmes que le garde.** La table
//! des trois différences (`isAttackableTarget`, `isWithinPersecutionDistance`,
//! `getSearchRange`) est dans [`crate::entity_ai::combat`] ; elle n'est pas
//! recopiée. Ce qui est **propre au raider** et n'était porté nulle part :
//!
//! | Crochet | Corps à corps | Arc | Ce que ça change |
//! | --- | --- | --- | --- |
//! | `getAttackDistance` | `2.5` ou `2.9` (`:57-60`) | `20 * max(d, 2)` (`:149-153`) | la portée à laquelle le chemin s'arrête |
//! | la vitesse de `moveInAttackPosition` | `1.2` ou `1.44` (`:68-77`) | `1.1` fixe (`:190-195`) | le corps à corps accélère avec la difficulté, l'arc non |
//! | `getAttackDelay` | `30` (`:62-66`) | `60`, ou `10` sur une cible volante (`:155-164`) | la cadence |
//! | `pierceLevel` | — | `2` au-dessus de `3.0` de difficulté (`:120-123`) | une flèche traverse |
//! | dégâts | l'attribut `mc_mob_damage` (`:42`) | le même attribut, ou **`10` en dur** sur une cible volante (`:112-118`) | la seule valeur qui n'est pas l'attribut |
//!
//! **La difficulté d'un camp ne débloque rien, jamais.** Voir
//! [`Subject::effective_difficulty`] : `getDifficulty()` répond `1.0` pour toute
//! entité de camp, donc `1.0 < 1.9` (portée étendue), `1.0 < 2.3` (vitesse) et
//! `1.0 > 3.0` est faux (percement) : un archer de camp perce **toujours** à zéro
//! flèche, en Easy comme en Hard. C'est mesuré par
//! `tests::a_camp_archer_never_pierces`.
//!
//! **Ce que Java ne fait pas, et que le port ne fait donc pas non plus.** Les deux
//! archers amazons redéfinissent `getAttackDelayModifier()` à `2`
//! (`raider/amazons/EntityArcherAmazonRaider.java:25-27`) — et **rien ne lit cette
//! méthode**. Mesuré : `grep -rn getAttackDelayModifier` sur les 4 377 fichiers
//! Java donne exactement trois occurrences (l'interface et ses deux
//! redéfinitions), zéro appel. `RaiderRangedAI.getAttackDelay` rend 60 ou 10 sans
//! jamais consulter le modificateur : une archère amazon tire à la même cadence
//! qu'un archer barbare. Le port suit le code, pas l'intention, et
//! [`ranged_delay`] ignore [`crate::entity_mobs::types::Delay`].
//!
//! **Une cible volante est une exception à trois branches.** `flightCounter`
//! s'incrémente à chaque tique où la cible est en vol et se remet à zéro dès
//! qu'elle ne l'est plus (`:82-89`) ; au-delà de 5, l'attaque est toujours permise
//! (`:91-95`), la flèche perce l'armure du joueur, brûle 10 s et fait 10 dégâts
//! fixes (`:113-118`), et la cadence passe à 10 tiques (`:158-161`). Le compteur
//! est la mémoire de l'AI, donc [`FlightCounter`] est un fait et non un `static`.

use crate::entity_ai::facts::CombatFacts;
use crate::entity_ai::goals::Rule;
use crate::entity_mobs::constants as k;

use super::facts::{
    ARROW_PIERCE_DIFFICULTY, ARROW_PIERCE_LEVEL, ARROW_VELOCITY, BASE_PITCH, BOW_HOLDING_DELAY,
    FLIGHT_COUNTER_LIMIT, FLYING_ARROW_DAMAGE, FLYING_ARROW_FIRE_SECONDS, FLYING_ATTACK_DELAY,
    PITCH_DIVIDER, PITCH_MULTIPLIER, RANGED_ATTACK_DELAY, RANGED_MAX_DISTANCE, RANGED_MOVE_SPEED,
};
use super::facts::Subject;
use super::goals::AttackState;

// ---------------------------------------------------------------------------
// 1. Les six crochets
// ---------------------------------------------------------------------------

/// Ce qu'un raider répond aux six méthodes que `AttackMoveAI` laisse ouvertes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hooks {
    /// `getAttackDistance()`.
    pub attack_distance: f64,
    /// `getAttackDelay()`.
    pub attack_delay: u32,
    /// La vitesse passée à `walkToPos` par `moveInAttackPosition`.
    pub move_speed: f64,
    /// `MAX_…_PERSECUTION_DISTANCE` au carré : au-delà, la cible est lâchée.
    pub persecution_sqr: f64,
    /// `getSearchRange()` — **0** pour les deux, voir [`crate::entity_ai::combat`].
    pub search_range: u32,
}

/// `RaiderMeleeAI.getAttackDistance()` (`:57-60`) :
/// `difficulty < 1.9 ? 2.5 : 2.5 + 0.4`.
pub fn melee_reach(difficulty: f64) -> f64 {
    if difficulty < k::EXTENDED_REACH_DIFFICULTY.v() {
        k::MIN_DISTANCE_FOR_ATTACK.v()
    } else {
        k::MIN_DISTANCE_FOR_ATTACK.v() + k::EXTENDED_REACH.v()
    }
}

/// La vitesse de `RaiderMeleeAI.moveInAttackPosition` (`:75`) :
/// `difficulty < 2.3 ? 1.2 : 1.2 * 1.2` = **1.44**.
///
/// `1.2 * 1.2` n'est pas `1.44` au bit près en IEEE-754 ? Si : les deux sont
/// exactement `1.4400000000000002` ici comme en Java, parce que c'est le même
/// produit. Le test le vérifie sur la valeur Java, pas sur une constante écrite à
/// la main.
pub fn melee_speed(difficulty: f64) -> f64 {
    if difficulty < k::ADD_SPEED_DIFFICULTY.v() {
        k::BASE_COMBAT_SPEED.v()
    } else {
        k::BASE_COMBAT_SPEED.v() * k::BONUS_SPEED.v()
    }
}

/// `RaiderRangedAI.getAttackDistance()` (`:149-153`) : `20 * max(d, 2.0)`.
///
/// **Le `max(…, 2.0)` est la raison pour laquelle un archer de camp tire à 40
/// blocs** : sa difficulté de but est 1, et 20 × 2 = 40. Ce n'est pas une portée
/// de tir — c'est la distance à laquelle `moveInAttackPosition` cesse d'approcher,
/// la flèche partant de là où l'IA s'arrête.
pub fn ranged_reach(difficulty: f64) -> f64 {
    RANGED_MAX_DISTANCE.v() * difficulty.max(2.0)
}

/// `RaiderRangedAI.getAttackDelay()` (`:155-164`) : 10 tiques sur une cible
/// volante, 60 sinon.
///
/// Le modificateur `getAttackDelayModifier()` n'est **pas** appliqué : personne ne
/// l'appelle (voir l'en-tête).
pub fn ranged_delay(flying: bool) -> u32 {
    if flying {
        FLYING_ATTACK_DELAY.v() as u32
    } else {
        RANGED_ATTACK_DELAY.v() as u32
    }
}

/// Le `pierceLevel` d'une flèche (`:120-123`) : `Some(2)` au-dessus de `3.0` de
/// difficulté, `None` sinon.
pub fn arrow_pierce(difficulty: f64) -> Option<u8> {
    if difficulty > ARROW_PIERCE_DIFFICULTY.v() {
        Some(ARROW_PIERCE_LEVEL.v() as u8)
    } else {
        None
    }
}

/// Les dégâts de base de la flèche (`:112`) : l'attribut `mc_mob_damage`.
pub fn arrow_damage(attribute_value: f64) -> f64 {
    attribute_value
}

/// Les dégâts d'une flèche sur une **cible volante** (`:117`) : `10`, en dur, quel
/// que soit l'attribut.
pub fn flying_arrow_damage() -> f64 {
    FLYING_ARROW_DAMAGE.v()
}

/// `arrowEntity.setSecondsOnFire(10)` (`:116`) : la flèche d'une cible volante
/// l'enflamme dix secondes.
pub fn flying_arrow_fire_seconds() -> i32 {
    FLYING_ARROW_FIRE_SECONDS.v() as i32
}

/// `getRandomPitch()` (`:144-147`) : `1.0 / (roll * 0.4 + 0.8)`.
///
/// Le tirage est un fait : l'appelant fournit `nextDouble()`, donc le son est
/// rejouable.
pub fn pitch(roll: f64) -> f64 {
    PITCH_DIVIDER.v() / (roll * PITCH_MULTIPLIER.v() + BASE_PITCH.v())
}

/// `canAttack()` (`:166-175`) : l'arc est bandé dès qu'il reste **au moins
/// quarante** tiques avant le tir (`nextAttackTime - 40 >= gameTime`), et la
/// méthode rend **toujours** `true`.
///
/// Le sens de l'inégalité surprend : ce n'est pas « dans les quarante dernières
/// tiques » mais « tant qu'il en reste quarante ou plus », donc l'arc se bande tôt
/// et se garde bandé. Le booléen de retour n'est pas « puis-je attaquer » : c'est
/// une constante.
pub fn begins_drawing(next_attack_time: i64, game_time: i64) -> bool {
    next_attack_time - BOW_HOLDING_DELAY.v() >= game_time
}

/// `CombatUtils.shootArrow(arrow, target, 10.0f)` (`:126`) : la vitesse initiale.
pub fn arrow_velocity() -> f64 {
    ARROW_VELOCITY.v()
}

/// `getAttackDelayModifier` non consulté : exposé pour que le rapport puisse citer
/// la mesure sans la réécrire.
pub fn ignored_delay_modifier() -> &'static str {
    "core/entity/mobs/raider/amazons/EntityArcherAmazonRaider.java:25-27 (aucun appel)"
}

// ---------------------------------------------------------------------------
// 2. La persécution, et pourquoi 64 et 80
// ---------------------------------------------------------------------------

/// `isWithinPersecutionDistance` du corps à corps :
/// `distSqr <= MAX_MELEE_RAIDER_PERSECUTION_DISTANCE²` (`:87-90`).
pub fn melee_persecution_sqr() -> f64 {
    let d = k::MAX_MELEE_RAIDER_PERSECUTION_DISTANCE.v();
    d * d
}

/// Celui de l'arc : `MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE²` (`:205-208`),
/// c'est-à-dire `(64 + 16)² = 6400` (`RaiderConstants.java:75`).
pub fn archer_persecution_sqr() -> f64 {
    let d = k::MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE.v();
    d * d
}

/// Vrai si la cible est encore à portée de persécution.
///
/// **La comparaison est sur le carré**, comme Java (`:89`) : comparer les distances
/// elles-mêmes demanderait une racine et ne donnerait pas le même booléen sur les
/// cas limites.
pub fn within_melee_persecution(distance_sqr: f64) -> bool {
    distance_sqr <= melee_persecution_sqr()
}

/// Idem pour l'arc.
pub fn within_archer_persecution(distance_sqr: f64) -> bool {
    distance_sqr <= archer_persecution_sqr()
}

// ---------------------------------------------------------------------------
// 3. La cible est-elle attaquable
// ---------------------------------------------------------------------------

/// `isAttackableTarget` — identique dans les deux fichiers
/// (`RaiderMeleeAI.java:80-84`, `RaiderRangedAI.java:197-202`).
///
/// `(target.getType().is(ModTags.raider_targets) && !target.isInvisible())`
/// `|| (target instanceof Player && !isCreative() && !isSpectator())`.
///
/// **Une cible invisible est ignorée même si elle porte le tag**, et un joueur
/// créatif n'est **jamais** attaqué — pas même s'il frappe. La table de menace
/// peut le contenir, le crochet refuse.
pub fn attackable(tagged: bool, invisible: bool, is_player: bool, creative: bool, spectator: bool) -> bool {
    (tagged && !invisible) || (is_player && !creative && !spectator)
}

// ---------------------------------------------------------------------------
// 4. Le compteur de vol
// ---------------------------------------------------------------------------

/// `flightCounter` (`RaiderRangedAI.java:70`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlightCounter {
    /// La valeur courante.
    pub count: u32,
}

impl FlightCounter {
    /// `isInDistanceForAttack` (`:80-98`) : incrémente si la cible vole, remet à
    /// zéro sinon.
    pub fn observe(&mut self, flying: bool) {
        if flying {
            self.count += 1;
        } else {
            self.count = 0;
        }
    }

    /// `flightCounter > 5` (`:91`) : la cible est tenue pour volante.
    pub fn is_flying(&self) -> bool {
        i64::from(self.count) > FLIGHT_COUNTER_LIMIT.v()
    }
}

// ---------------------------------------------------------------------------
// 5. Les crochets d'un type
// ---------------------------------------------------------------------------

/// Les crochets du corps à corps d'un raider.
pub fn melee_hooks(subject: &Subject) -> Hooks {
    let difficulty = subject.effective_difficulty();
    Hooks {
        attack_distance: melee_reach(difficulty),
        attack_delay: k::MELEE_ATTACK_DELAY.v() as u32,
        move_speed: melee_speed(difficulty),
        persecution_sqr: melee_persecution_sqr(),
        // `getSearchRange()` (`:92-96`) : **0**, la boîte de recherche s'effondre.
        search_range: 0,
    }
}

/// Les crochets de l'arc d'un raider.
pub fn ranged_hooks(subject: &Subject, flight: &FlightCounter) -> Hooks {
    let difficulty = subject.effective_difficulty();
    Hooks {
        attack_distance: ranged_reach(difficulty),
        attack_delay: ranged_delay(flight.is_flying()),
        // `COMBAT_MOVEMENT_SPEED` (`:53`) : fixe, la difficulté n'y touche pas.
        move_speed: RANGED_MOVE_SPEED.v(),
        persecution_sqr: archer_persecution_sqr(),
        search_range: 0,
    }
}

/// Écrit les crochets dans les faits de la machine de combat partagée, pour que
/// [`crate::entity_ai::combat::machine`] tourne sans savoir qu'elle porte un raider.
///
/// Java ne fait pas autrement : `AttackMoveAI` lit ces six méthodes par polymorphisme.
/// Ce que ce module évite, c'est de reconstruire une seconde machine.
pub fn fill(
    facts: &mut CombatFacts,
    hooks: &Hooks,
    attackable_target: bool,
    distance_sqr: f64,
) {
    facts.attack_distance = hooks.attack_distance;
    facts.attack_delay = hooks.attack_delay as i32;
    facts.attackable = attackable_target;
    facts.within_persecution = distance_sqr <= hooks.persecution_sqr;
}

// ---------------------------------------------------------------------------
// 6. La table des transitions, partagée avec les gardes
// ---------------------------------------------------------------------------

/// Le raider ne déclare **aucune** transition : les quatre viennent de
/// `TargetAI`/`AttackMoveAI` et sont celles de
/// [`crate::entity_ai::goals::COMBAT_TABLE`]. Cette table n'existe que pour que
/// `tests.rs` puisse vérifier que le raider n'en ajoute pas une cinquième — un
/// ajout silencieux serait une divergence.
pub const RAIDER_COMBAT_TABLE: [Rule<AttackState>; 0] = [];

/// Le nombre de transitions ajoutées par les deux AI de combat de raider.
pub fn added_transitions() -> usize {
    RAIDER_COMBAT_TABLE.len()
}
