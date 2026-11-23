//! La potion du druide : la trajectoire, la zone qu'elle touche, les effets qu'elle
//! donne et l'ordre dans lequel ils tombent.
//!
//! Java de référence : `core/entity/other/DruidPotionEntity.java`, 177 lignes, plus
//! les trois constantes de `DruidCombatAI` qui la nourrissent (`:56`, `:61`, `:76`) et
//! les deux nombres que l'IA calcule avant de la lancer (`:138`, `:140`).
//!
//! | Ce que Java décide | Valeur | Ligne |
//! | --- | --- | --- |
//! | propriétaire | un citoyen dont le métier est `JobDruid`, ou **rien du tout** | `:76-78`, `:126-136` |
//! | boîte interrogée | `getBoundingBox().inflate(4, 2, 4)` | `:79` |
//! | entité affectable | `isAffectedByPotions()` | `:85` |
//! | portée | `distanceToSqr < 16.0` — **au carré**, strictement | `:41`, `:88` |
//! | atténuation | `1 - sqrt(d²) / 4` | `:90` |
//! | touche directe | atténuation forcée à `1.0` | `:91-94` |
//! | filtre | `BiPredicate<LivingEntity, MobEffect>`, ou aucun | `:52`, `:98` |
//! | effet instantané | `applyInstantenousEffect(…)`, durée ignorée | `:100-103` |
//! | effet temporisé | `(int)(atténuation * durée)` ticks | `:106-111` |
//! | origine du jet | `thrower.getY() + 1` | `:155` |
//! | cible visée | `target.eyeY - 1.1 - thrower.getY()`, plus `0.2 × distance` | `:162-167` |
//! | son | `WITCH_THROW`, volume `1.0`, hauteur `0.8 + roll × 0.4` | `:157` |
//!
//! **Le refus est le cœur de la classe, et Java ne le dit pas.** `applySplash` est une
//! **surcharge** : elle remplace celle de vanilla (`ThrownPotion`). Si le propriétaire
//! n'est pas un citoyen druide, la méthode sort sans rien faire — donc **rien ne
//! s'éclabousse**, pas même l'éclaboussure vanilla. Une potion de druide lancée par
//! autre chose qu'un druide ne soigne ni ne blesse personne. Le port nomme cette
//! sortie ([`Refusal`]) parce qu'un silence ne se journalise pas.
//!
//! **Quatre défauts du Java, gardés et nommés** (`RAPPORT.md` §3) :
//!
//! 1. `MAX_DISTANCE` vaut `16.0` et se compare à un `distanceToSqr` (`:41`, `:88`) :
//!    c'est une **portée de quatre blocs**, pas de seize. Le nom ment, la valeur non.
//! 2. `MIN_DURATION = 20` (`:46`) n'est **lu nulle part** — `grep` sur tout l'arbre ne
//!    rend que la déclaration. Une cible prise au bord de la zone reçoit donc un effet
//!    de **zéro tick**, que `living_add_effect` accepte (`host/living.rs:347-356` :
//!    « the duration is -1 (infinite) or ticks »).
//! 3. `SPLASH_HEIGTH` (`:36`) est mal orthographié — `HEIGHT`. Le port écrit
//!    `SPLASH_HEIGHT` et le dit, plutôt que de propager la faute dans une API neuve.
//! 4. Le diviseur de `:90` est le **littéral** `4.0D`, pas `SPLASH_SIZE` : les deux
//!    valent quatre aujourd'hui et changer l'un ne changerait pas l'autre.
//!
//! **Ce que ce fichier ne décide pas.** Le choix de l'effet (les deux tables
//! `SUPPORT`/`ADVERSE` et le dé) est `DruidCombatAI.doAttack` (`:145-172`), qui
//! appartient à `entity_ai` — ce module ne reçoit que la liste d'effets déjà choisie,
//! comme Java la reçoit dans `applySplash(List<MobEffectInstance>, Entity)`. Le
//! contenu de la liste vient d'une `ItemStack` (`PotionUtils.getCustomEffects`), que
//! la table d'items du port ne décompose pas : elle est donnée en argument.

use crate::entity_ai::threat::EntityId;
use crate::entity_ai::{JobKind, Tuned, TunedF};

// ---------------------------------------------------------------------------
// 1. Les constantes, avec leur ligne
// ---------------------------------------------------------------------------

/// `SPLASH_SIZE = 4.0D` (`:31`) : la demi-largeur de la boîte de l'éclaboussure.
pub const SPLASH_SIZE: TunedF = TunedF::new(4.0, "core/entity/other/DruidPotionEntity.java:31");

/// `SPLASH_HEIGTH = 2.0D` (`:36`) : la demi-hauteur. Java l'orthographie `HEIGTH` ;
/// le port garde la valeur et corrige le nom, en le disant ici.
pub const SPLASH_HEIGHT: TunedF = TunedF::new(2.0, "core/entity/other/DruidPotionEntity.java:36");

/// `MAX_DISTANCE = 16.0D` (`:41`), comparée à `distanceSqr` (`:88`) : la portée est
/// la **racine** de seize, donc quatre blocs.
pub const MAX_DISTANCE: TunedF = TunedF::new(16.0, "core/entity/other/DruidPotionEntity.java:41");

/// `MIN_DURATION = 20` (`:46`) — **déclarée et jamais lue**. Conservée pour que le
/// lecteur voie la borne que l'auteur a voulue, et pour qu'un test épingle son
/// inutilité.
pub const MIN_DURATION: Tuned = Tuned::new(20, "core/entity/other/DruidPotionEntity.java:46");

/// Le `4.0D` de `1.0D - Math.sqrt(distanceSq) / 4.0D` (`:90`) : un **littéral**, pas
/// `SPLASH_SIZE`.
pub const FALLOFF_DIVISOR: TunedF =
    TunedF::new(4.0, "core/entity/other/DruidPotionEntity.java:90");

/// `.sized(0.25F, 0.25F)` (`apiimp/initializer/EntityInitializer.java:207`) : la
/// boîte de l'entité potion, largeur **et** hauteur.
pub const POTION_SIZE: TunedF = TunedF::new(0.25, "apiimp/initializer/EntityInitializer.java:207");

/// `thrower.getY() + 1` (`:155`) : la potion naît un bloc au-dessus des pieds.
pub const SPAWN_RISE: TunedF = TunedF::new(1.0, "core/entity/other/DruidPotionEntity.java:155");

/// `target.getEyeY() - (double) 1.1F` (`:163`) : l'œil de la cible, baissé de 1,1.
///
/// Nommé `AIM_DROP` et non `EYE_DROP` parce que [`super::fire_arrow::EYE_DROP`] est un
/// **autre** nombre (dix centimètres sous l'œil du lanceur, `:27`) : deux constantes du
/// même nom dans un module se confondent à la lecture.
pub const AIM_DROP: TunedF = TunedF::new(1.1, "core/entity/other/DruidPotionEntity.java:163");

/// `y + distance * 0.2` (`:167`) : la part de la distance horizontale ajoutée à la
/// composante verticale du jet — l'arc qui fait retomber la potion sur sa cible.
pub const ARC: TunedF = TunedF::new(0.2, "core/entity/other/DruidPotionEntity.java:167");

/// `playSound(…, WITCH_THROW, …, 1.0F, …)` (`:157`) : le volume.
pub const WITCH_THROW_VOLUME: TunedF =
    TunedF::new(1.0, "core/entity/other/DruidPotionEntity.java:157");

/// `0.8F + thrower.getRandom().nextFloat() * 0.4F` (`:157`), la base.
pub const WITCH_THROW_PITCH: TunedF =
    TunedF::new(0.8, "core/entity/other/DruidPotionEntity.java:157");

/// …et l'amplitude du tirage, `0.4F` sur la même ligne.
pub const WITCH_THROW_PITCH_SPREAD: TunedF =
    TunedF::new(0.4, "core/entity/other/DruidPotionEntity.java:157");

/// `DruidCombatAI.POTION_VELOCITY = 0.5f` (`DruidCombatAI.java:76`), passée en
/// argument à `throwPotionAt` (`DruidCombatAI.java:162`).
///
/// La constante vit dans l'IA et non dans l'entité : le port la nomme ici parce que
/// c'est le seul appelant, et parce qu'une vitesse de jet sans sa ligne serait un
/// nombre magique dans les tests.
pub const POTION_VELOCITY: TunedF =
    TunedF::new(0.5, "core/entity/ai/workers/guard/DruidCombatAI.java:76");

// ---------------------------------------------------------------------------
// 2. Qui lance, et le refus de Java
// ---------------------------------------------------------------------------

/// Ce que `getOwner()` et la condition de `:76-78` disent du propriétaire.
///
/// Java écrit **une** condition à trois termes, et deux d'entre eux sont distincts
/// dans le port :
///
/// ```java
/// if (citizen != null && citizen.getCitizenData() != null
///     && citizen.getCitizenData().getJob() instanceof JobDruid)
/// ```
///
/// `citizen != null` est le `super.getOwner() instanceof AbstractEntityCitizen` de
/// `:130-136` ; `getCitizenData() != null` est l'état « non câblé » que
/// [`crate::entity::data`] autorise ; le troisième terme est le métier, que
/// [`JobKind`] nomme déjà. Les quatre réponses ci-dessous sont donc les quatre cas de
/// Java, et trois d'entre eux sortent en silence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four terms of the one Java condition
pub enum Owner {
    /// `super.getOwner()` n'est pas un `AbstractEntityCitizen` — la surcharge de
    /// `getOwner()` rend `null` (`:126-136`).
    NotACitizen,
    /// Un citoyen sans données de citoyen : `:77` refuse.
    Unwired,
    /// Un citoyen câblé dont le métier n'est pas `JobDruid` (`:77`).
    NotADruid(JobKind),
    /// `job instanceof JobDruid` : la seule valeur qui laisse passer.
    Druid,
}

impl Owner {
    /// La condition entière, telle que Java l'écrit.
    pub const fn is_druid(self) -> bool {
        matches!(self, Owner::Druid)
    }
}

/// Pourquoi `applySplash` ne fait rien (`:76`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one per non-druid owner
pub enum Refusal {
    /// Le propriétaire n'est pas un citoyen (`:76`, `:130-136`).
    NotACitizen,
    /// Le citoyen n'a pas de données (`:77`).
    Unwired,
    /// Le citoyen n'est pas druide (`:77`).
    NotADruid {
        /// Le métier qu'il a, pour le journal.
        job: JobKind,
    },
}

impl Refusal {
    /// Le nom du refus, pour un journal ou un test.
    pub fn name(self) -> &'static str {
        match self {
            Refusal::NotACitizen => "entity_other.potion.not_a_citizen",
            Refusal::Unwired => "entity_other.potion.unwired",
            Refusal::NotADruid { .. } => "entity_other.potion.not_a_druid",
        }
    }

    /// La ligne Java qui le décide.
    pub const fn source(self) -> &'static str {
        match self {
            Refusal::NotACitizen => "DruidPotionEntity.java:76",
            Refusal::Unwired => "DruidPotionEntity.java:77",
            Refusal::NotADruid { .. } => "DruidPotionEntity.java:77",
        }
    }

    /// Le refus que le propriétaire nomme, ou `None` pour un druide.
    pub const fn of(owner: Owner) -> Option<Refusal> {
        match owner {
            Owner::Druid => None,
            Owner::NotACitizen => Some(Refusal::NotACitizen),
            Owner::Unwired => Some(Refusal::Unwired),
            Owner::NotADruid(job) => Some(Refusal::NotADruid { job }),
        }
    }
}

// ---------------------------------------------------------------------------
// 3. Les effets : les six du druide, et ce que Java sait d'eux
// ---------------------------------------------------------------------------

/// Les six effets qu'un druide peut lancer, nommés par la constante Java qui les
/// choisit.
///
/// Les tables sont `DruidCombatAI` : quatre « de soutien » (`:56`) et deux
/// « néfastes » (`:61`). Le port les garde ici parce que la potion est leur seul
/// consommateur, et parce que `:100` demande d'eux une chose que la table d'items ne
/// sait pas dire : s'ils sont **instantanés**.
///
/// L'identité d'un effet n'est pas écrite : un `EffectKey` est un créneau rendu par
/// l'hôte (`content/registry_keys.rs:323-339`), jamais une chaîne qu'un mod déclare.
/// L'appelant le résout par `effect_key` (`host/keys.rs:28`) et construit son
/// `ActiveEffect`. C'est la même frontière que [`crate::items_scrolls::Effect`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the six effects of the druid's two tables and nothing else
pub enum EffectKind {
    /// `MobEffects.DAMAGE_BOOST` — soutien (`DruidCombatAI.java:56`).
    DamageBoost,
    /// `MobEffects.SATURATION` — soutien (`:56`).
    Saturation,
    /// `MobEffects.HEAL` — soutien (`:56`), et le seul **instantané** des six.
    Heal,
    /// `MobEffects.DAMAGE_RESISTANCE` — soutien (`:56`).
    DamageResistance,
    /// `MobEffects.MOVEMENT_SLOWDOWN` — néfaste (`:61`).
    MovementSlowdown,
    /// `MobEffects.WEAKNESS` — néfaste (`:61`).
    Weakness,
}

/// `SUPPORT_EFFECTS` (`DruidCombatAI.java:56`), dans l'ordre de la liste : l'index
/// que `nextInt(gotMaterial ? 4 : 1)` tire (`:157`).
pub const SUPPORT_EFFECTS: [EffectKind; 4] = [
    EffectKind::DamageBoost,
    EffectKind::Saturation,
    EffectKind::Heal,
    EffectKind::DamageResistance,
];

/// `ADVERSE_EFFECTS` (`DruidCombatAI.java:61`), dans l'ordre de la liste : l'index
/// que `nextInt(gotMaterial ? 2 : 1)` tire (`:152`).
pub const ADVERSE_EFFECTS: [EffectKind; 2] = [EffectKind::MovementSlowdown, EffectKind::Weakness];

impl EffectKind {
    /// La constante Java, épelée comme la source l'épelle.
    pub const fn java(self) -> &'static str {
        match self {
            EffectKind::DamageBoost => "MobEffects.DAMAGE_BOOST",
            EffectKind::Saturation => "MobEffects.SATURATION",
            EffectKind::Heal => "MobEffects.HEAL",
            EffectKind::DamageResistance => "MobEffects.DAMAGE_RESISTANCE",
            EffectKind::MovementSlowdown => "MobEffects.MOVEMENT_SLOWDOWN",
            EffectKind::Weakness => "MobEffects.WEAKNESS",
        }
    }

    /// `effect.isInstantenous()` (`:100`).
    ///
    /// **Un des six seulement.** En vanilla, la question est celle de
    /// `InstantenousMobEffect`, dont héritent `HealEffect` et `HarmEffect` : un effet
    /// instantané n'a pas de durée, il s'applique une fois. `HEAL` est dans la table de
    /// soutien du druide ; `HARM` n'y est pas, donc le seul effet instantané que ce
    /// mod lance est un soin.
    ///
    /// Le SDK **ne pose pas cette question** : aucune méthode `effect_*` de `host/` ne
    /// dit si un effet est instantané (voir `MANQUANT.md` M-2). La classification est
    /// donc ici, à la main, et c'est la seule connaissance de ce fichier qui ne vienne
    /// pas d'une ligne de `minecolonies-src`.
    pub const fn is_instant(self) -> bool {
        matches!(self, EffectKind::Heal)
    }

    /// La table dont l'effet vient, pour le journal.
    pub const fn table(self) -> &'static str {
        match self {
            EffectKind::MovementSlowdown | EffectKind::Weakness => "DruidCombatAI.java:61",
            _ => "DruidCombatAI.java:56",
        }
    }
}

/// Une entrée de la liste d'effets que `applySplash` reçoit (`:74`), c'est-à-dire un
/// `MobEffectInstance` de la pile.
///
/// La durée est celle de l'instance : `time = primarySkill * 20`
/// (`DruidCombatAI.java:138`), posée par `PotionUtils.setCustomEffects` (`:161`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the instance's own fields
pub struct Carried {
    /// L'effet.
    pub effect: EffectKind,
    /// `getDuration()`.
    pub ticks: i32,
    /// `getAmplifier()` — `gotMaterial ? 2 : 0` (`DruidCombatAI.java:161`).
    pub amplifier: i32,
    /// `isAmbient()`.
    pub ambient: bool,
    /// `isVisible()`.
    pub visible: bool,
}

impl Carried {
    /// Une instance telle que `DruidCombatAI` la pose, `new MobEffectInstance(effect,
    /// time, amplifier)` (`:161`) : le constructeur à **trois** arguments laisse
    /// `ambient` et `visible` à `true`, et c'est donc `true` que la potion propage
    /// (`:110-111`). L'appelant peut en changer.
    pub const fn new(effect: EffectKind, ticks: i32, amplifier: i32) -> Carried {
        Carried {
            effect,
            ticks,
            amplifier,
            ambient: true,
            visible: true,
        }
    }
}

/// Le prédicat « aucun filtre » : Java accepte un `entitySelectionPredicate` `null`
/// (`:52`, `:98`) et laisse alors tout passer.
pub fn any(_: EntityId, _: EffectKind) -> bool {
    true
}

// ---------------------------------------------------------------------------
// 4. La zone, et la distance
// ---------------------------------------------------------------------------

/// La boîte de l'entité potion, `.sized(0.25F, 0.25F)` (`EntityInitializer.java:207`)
/// posée à `position`.
///
/// Vanilla place la boîte d'une entité **centrée** en `x`/`z` et **assise** en `y` :
/// `[x - w/2, y, z - w/2] .. [x + w/2, y + h, z + w/2]`. C'est ce que
/// `getBoundingBox()` rend, et c'est pourquoi la boîte de l'éclaboussure n'est pas
/// symétrique en `y` (voir [`splash_box`]).
pub fn potion_box(position: [f64; 3]) -> [[f64; 3]; 2] {
    let size = POTION_SIZE.v();
    let half = size / 2.0;
    [
        [position[0] - half, position[1], position[2] - half],
        [position[0] + half, position[1] + size, position[2] + half],
    ]
}

/// `getBoundingBox().inflate(SPLASH_SIZE, SPLASH_HEIGTH, SPLASH_SIZE)` (`:79`) : les
/// deux coins de la boîte que la requête du monde interroge.
///
/// **Deux blocs en dessous, deux et quart au-dessus.** La boîte de la potion va de
/// `y` à `y + 0.25` ; `inflate(4, 2, 4)` pousse chaque face vers l'extérieur, donc la
/// boîte cherche de `y - 2` à `y + 2.25`. Une cible en dessous de la potion est vue
/// moins loin qu'une cible au-dessus, de la hauteur de la potion elle-même. Ce n'est
/// pas une règle du mod, c'est ce que `AABB.inflate` fait d'un point qui n'est pas au
/// centre — et c'est invisible à la lecture du seul nom `SPLASH_HEIGTH`.
pub fn splash_box(position: [f64; 3]) -> [[f64; 3]; 2] {
    let [min, max] = potion_box(position);
    let [size, height] = [SPLASH_SIZE.v(), SPLASH_HEIGHT.v()];
    [
        [min[0] - size, min[1] - height, min[2] - size],
        [max[0] + size, max[1] + height, max[2] + size],
    ]
}

/// `AABB.intersects`, la question que la requête du monde pose à chaque entité — et
/// que `host/levels.rs:308-313` documente : « Face-only contact does not intersect ».
///
/// Les quatre comparaisons sont **strictes** : deux boîtes qui se touchent par une
/// face ne se rencontrent pas. C'est vanilla, et le SDK le dit à sa manière.
pub fn overlaps(a: [[f64; 3]; 2], b: [[f64; 3]; 2]) -> bool {
    let [a_min, a_max] = a;
    let [b_min, b_max] = b;
    let mut axis = 0;
    while axis < 3 {
        if !(a_min[axis] < b_max[axis] && a_max[axis] > b_min[axis]) {
            return false;
        }
        axis += 1;
    }
    true
}

/// `Entity.distanceToSqr(Entity)` : la distance **au carré** entre les deux positions,
/// pas entre les deux boîtes.
pub fn distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

/// `1.0D - Math.sqrt(distanceSq) / 4.0D` (`:90`) : une atténuation linéaire, `1.0` au
/// contact et `0.0` à quatre blocs.
///
/// Le test de portée (`< 16`) garantit `sqrt(d²) < 4`, donc l'atténuation est
/// strictement positive en pratique — mais le zéro s'atteint par le bas, et la durée
/// qui en sort est le sujet de [`Touch::Timed`].
pub fn falloff(distance_sq: f64) -> f64 {
    1.0 - distance_sq.sqrt() / FALLOFF_DIVISOR.v()
}

// ---------------------------------------------------------------------------
// 5. La résolution du toucher
// ---------------------------------------------------------------------------

/// Une entité vivante que la requête de la boîte a rendue — `getEntitiesOfClass
/// (LivingEntity.class, axisalignedbb)` (`:80`).
///
/// L'ordre de la liste est celui du moteur et **compte** : il décide l'ordre des
/// entrées dans [`Splash::touches`], donc l'ordre dans lequel deux effets instantanés
/// tombent sur deux entités.
#[derive(Clone, Copy, Debug, PartialEq)]
// not Eq: `pos` and nothing else, but a position is a float
pub struct Candidate {
    /// L'entité.
    pub id: EntityId,
    /// `livingentity.position()` — ce que `distanceToSqr` mesure.
    pub pos: [f64; 3],
    /// `livingentity.isAffectedByPotions()` (`:85`).
    ///
    /// **Une question dont le SDK porte une homonyme trompeuse** :
    /// `living_potion_affected(living, effect)` (`host/living.rs:44`) est
    /// `LivingEntity.hasEffect`, c'est-à-dire « porte déjà cet effet ». La question de
    /// Java est l'inverse d'un cadavre : l'état d'une entité morte, que
    /// `living_alive` (`host/living.rs:123`) et `entity_is_valid`
    /// (`host/entities.rs:41`) permettent de composer. L'appelant donne la réponse ;
    /// voir `MANQUANT.md` M-1.
    pub affected_by_potions: bool,
}

/// Ce qu'un effet applique à une entité, une fois le toucher résolu.
#[derive(Clone, Copy, Debug, PartialEq)]
// not Eq: `factor` is a float
pub enum Touch {
    /// `livingentity.addEffect(new MobEffectInstance(effect, duration, amplifier,
    /// ambient, visible))` (`:107-111`).
    Timed {
        /// La cible.
        target: EntityId,
        /// L'effet.
        effect: EffectKind,
        /// `(int) (d1 * getDuration())` (`:106`) — peut valoir **zéro**
        /// ([`MIN_DURATION`] n'est jamais appliquée).
        ticks: i32,
        /// `getAmplifier()`.
        amplifier: i32,
        /// `isAmbient()`.
        ambient: bool,
        /// `isVisible()`.
        visible: bool,
        /// `showIcon`.
        ///
        /// Le constructeur à cinq arguments de `MobEffectInstance` (celui de `:107`)
        /// délègue aux six en passant `visible` deux fois : l'icône du HUD suit la
        /// visibilité. Règle vanilla, citée par classe et non par ligne (§6 du
        /// rapport).
        show_icon: bool,
    },
    /// `effect.applyInstantenousEffect(this, this.getOwner(), livingentity,
    /// effectinstance.getAmplifier(), d1)` (`:102`).
    ///
    /// **La durée n'est pas lue** : un soin instantané porté par une instance de 200
    /// ticks s'applique une fois. Le montant, lui, appartient à la classe de l'effet
    /// (`4 << amplifier` multiplié par `factor` pour un soin) et **reste dehors** —
    /// voir `MANQUANT.md` M-3.
    Instant {
        /// La cible.
        target: EntityId,
        /// L'effet.
        effect: EffectKind,
        /// `getAmplifier()`.
        amplifier: i32,
        /// `d1` : l'atténuation, ou `1.0` pour une touche directe.
        factor: f64,
    },
}

impl Touch {
    /// La cible, quel que soit l'effet.
    pub fn target(self) -> EntityId {
        match self {
            Touch::Timed { target, .. } | Touch::Instant { target, .. } => target,
        }
    }

    /// L'effet appliqué.
    pub fn effect(self) -> EffectKind {
        match self {
            Touch::Timed { effect, .. } | Touch::Instant { effect, .. } => effect,
        }
    }

    /// Le nom de l'application, pour un journal ou un test.
    pub fn name(self) -> &'static str {
        match self {
            Touch::Timed { .. } => "entity_other.potion.timed",
            Touch::Instant { .. } => "entity_other.potion.instant",
        }
    }

    /// La ligne Java de l'application.
    pub fn source(self) -> &'static str {
        match self {
            Touch::Timed { .. } => "DruidPotionEntity.java:107",
            Touch::Instant { .. } => "DruidPotionEntity.java:102",
        }
    }
}

/// Ce qui a été écarté, et pourquoi. Java ne le dit pas : il `continue`.
#[derive(Clone, Copy, Debug, PartialEq)]
// not Eq: `distance_sq` is a float
pub enum Skip {
    /// `!livingentity.isAffectedByPotions()` (`:85`).
    Dead {
        /// La cible écartée.
        target: EntityId,
    },
    /// `distanceSq >= MAX_DISTANCE` (`:88`) — la comparaison est `>=` parce que Java
    /// écrit `<`.
    TooFar {
        /// La cible écartée.
        target: EntityId,
        /// La distance au carré qui l'a écartée.
        distance_sq: f64,
    },
    /// Le prédicat a dit non **pour cet effet** (`:98`) : les autres effets de la pile
    /// peuvent encore passer sur la même entité.
    Vetoed {
        /// La cible.
        target: EntityId,
        /// L'effet refusé.
        effect: EffectKind,
    },
}

impl Skip {
    /// Le nom du refus, pour un journal ou un test.
    pub fn name(self) -> &'static str {
        match self {
            Skip::Dead { .. } => "entity_other.potion.dead",
            Skip::TooFar { .. } => "entity_other.potion.too_far",
            Skip::Vetoed { .. } => "entity_other.potion.vetoed",
        }
    }

    /// La ligne Java qui le décide.
    pub fn source(self) -> &'static str {
        match self {
            Skip::Dead { .. } => "DruidPotionEntity.java:85",
            Skip::TooFar { .. } => "DruidPotionEntity.java:88",
            Skip::Vetoed { .. } => "DruidPotionEntity.java:98",
        }
    }

    /// La cible écartée.
    pub fn target(self) -> EntityId {
        match self {
            Skip::Dead { target } | Skip::TooFar { target, .. } | Skip::Vetoed { target, .. } => {
                target
            }
        }
    }
}

/// Ce que l'éclaboussure a décidé : les applications, dans l'ordre, et les refus,
/// dans l'ordre où Java les rencontre.
#[derive(Clone, Debug, Default, PartialEq)]
// not Eq: `Touch` and `Skip` carry floats
pub struct Splash {
    /// Les applications, entité par entité puis effet par effet (`:83-118`).
    pub touches: Vec<Touch>,
    /// Les écartés, dans l'ordre des trois tests de Java.
    pub skips: Vec<Skip>,
}

impl Splash {
    /// Les cibles distinctes touchées au moins une fois, dans l'ordre du moteur.
    pub fn targets(&self) -> Vec<EntityId> {
        let mut seen: Vec<EntityId> = Vec::new();
        for touch in &self.touches {
            let target = touch.target();
            if !seen.contains(&target) {
                seen.push(target);
            }
        }
        seen
    }
}

/// Ce que `applySplash` répond.
#[derive(Clone, Debug, PartialEq)]
// not Eq: `Splash` carries floats
pub enum Answer {
    /// Le propriétaire n'est pas un druide : **rien** ne s'éclabousse, pas même le
    /// vanilla (`:76-78`).
    Refused(Refusal),
    /// La surcharge a tourné et rendu son plan.
    Applied(Splash),
}

impl Answer {
    /// Le nom de la réponse, pour un journal ou un test.
    pub fn name(&self) -> &'static str {
        match self {
            Answer::Refused(_) => "entity_other.potion.refused",
            Answer::Applied(_) => "entity_other.potion.applied",
        }
    }
}

/// `applySplash(effects, entity)` (`:73-120`), sans le monde.
///
/// **L'ordre de Java est la règle, et il est double** :
///
/// 1. la porte du propriétaire, **avant** toute lecture de la boîte : un non-druide ne
///    déclenche même pas la requête ;
/// 2. pour chaque entité de la liste, dans l'ordre du moteur : `isAffectedByPotions`
///    (`:85`), puis la portée (`:88`), puis — **pour chaque effet** — le prédicat
///    (`:98`) et la branche instantanée ou temporisée (`:100-112`).
///
/// Les deux boucles sont imbriquées dans cet ordre : l'**entité** est la boucle
/// extérieure. Deux effets instantanés sur deux entités tombent donc
/// `(A, e1), (A, e2), (B, e1), (B, e2)` — et l'ordre des deux effets sur une même
/// entité est celui de la pile, pas celui de la table du druide.
///
/// `wants` est le `BiPredicate<LivingEntity, MobEffect>` : il reçoit **l'effet
/// aussi**, donc il peut accorder un effet et refuser l'autre sur la même entité.
/// [`any`] est le prédicat `null` de Java.
///
/// **Le prédicat du druide est déjà porté ailleurs, et ce module ne le refait pas.**
/// `DruidCombatAI.doAttack` passe `(entity, eff) -> isAttackableTarget(user, entity)`
/// (`:153`) ou sa négation (`:157`). `isAttackableTarget` est
/// `crate::entity_ai::combat::guard_attackable_target`, dont les deux booléens de PvP
/// viennent de `crate::combat_threat::gate::AttackSubject` : c'est cet appel-là que le
/// `wants` d'un appelant réel branche, et ce module n'en recompose rien.
///
/// **La liste est celle du moteur, et c'est une dépendance.** Java interroge
/// `getEntitiesOfClass(LivingEntity.class, axisalignedbb)` (`:80`) : la boîte est un
/// filtre **avant** les trois tests ci-dessus. `resolve` ne refait pas ce filtre et ne
/// peut donc pas le rattraper — un appelant qui passe une entité que la boîte n'a pas
/// rendue la fait toucher si elle est à moins de quatre blocs, y compris **trois blocs
/// au-dessus** de la potion, ce que la boîte (`y + 2,25`) interdit. C'est
/// [`splash_box`] et [`overlaps`] qui répondent à cette question, du côté de
/// l'appelant.
pub fn resolve<P>(
    position: [f64; 3],
    owner: Owner,
    direct: Option<EntityId>,
    payload: &[Carried],
    wants: P,
    candidates: &[Candidate],
) -> Answer
where
    P: Fn(EntityId, EffectKind) -> bool,
{
    if let Some(refusal) = Refusal::of(owner) {
        return Answer::Refused(refusal);
    }

    let mut splash = Splash::default();
    for candidate in candidates {
        // `:85`
        if !candidate.affected_by_potions {
            splash.skips.push(Skip::Dead {
                target: candidate.id,
            });
            continue;
        }

        // `:87-88` — `<` strict : à seize au carré, la cible est dehors.
        let distance = distance_sq(position, candidate.pos);
        if distance >= MAX_DISTANCE.v() {
            splash.skips.push(Skip::TooFar {
                target: candidate.id,
                distance_sq: distance,
            });
            continue;
        }

        // `:90-94` — la touche directe prend `1.0`, quelle que soit sa distance.
        let mut factor = falloff(distance);
        if direct == Some(candidate.id) {
            factor = 1.0;
        }

        for carried in payload {
            // `:98`
            if !wants(candidate.id, carried.effect) {
                splash.skips.push(Skip::Vetoed {
                    target: candidate.id,
                    effect: carried.effect,
                });
                continue;
            }

            // `:100-103` — un effet instantané ignore sa durée.
            if carried.effect.is_instant() {
                splash.touches.push(Touch::Instant {
                    target: candidate.id,
                    effect: carried.effect,
                    amplifier: carried.amplifier,
                    factor,
                });
                continue;
            }

            // `:106-111` — `(int)` d'un `double` : troncature vers zéro, comme `as i32`.
            let ticks = (factor * carried.ticks as f64) as i32;
            splash.touches.push(Touch::Timed {
                target: candidate.id,
                effect: carried.effect,
                ticks,
                amplifier: carried.amplifier,
                ambient: carried.ambient,
                visible: carried.visible,
                show_icon: carried.visible,
            });
        }
    }

    Answer::Applied(splash)
}

// ---------------------------------------------------------------------------
// 6. Le jet
// ---------------------------------------------------------------------------

/// Le son de `:157` : `SoundEvents.WITCH_THROW`, dont l'id de registre est
/// `minecraft:entity.witch.throw`.
///
/// **Dérivé, pas mesuré** : le registre de sons de vanilla n'est pas dans cet arbre.
/// Il est résolu par `level_play_sound` (`host/levels.rs:1253`), dont la doc dit
/// « A `minecraft:` event must be registered » : une faute de frappe n'est pas jouée
/// plutôt que d'être confondue avec un autre son, et `false` le dit à l'appelant.
pub const WITCH_THROW_SOUND: &str = "minecraft:entity.witch.throw";

/// Ce qu'un `throwPotionAt` prépare, dans l'ordre où Java le fait (`:151-168`).
#[derive(Clone, Copy, Debug, PartialEq)]
// not Eq: positions, velocities and the pitch are floats
pub struct Shot {
    /// `setPos(thrower.getX(), thrower.getY() + 1, thrower.getZ())` (`:155`).
    pub spawn: [f64; 3],
    /// La direction passée à `shoot(x, y + distance * 0.2, z, …)` (`:167`), **non
    /// normalisée** : c'est `shoot` qui la met à l'échelle de `power`.
    pub aim: [f64; 3],
    /// `velocity` (`:167`) — l'appelant passe [`POTION_VELOCITY`].
    pub power: f32,
    /// `inaccuracy` (`:167`) — `99 / secondarySkill`, déjà porté par
    /// [`crate::entity_ai::combat::druid_inaccuracy`].
    pub inaccuracy: f32,
    /// Où le son est joué : `thrower.getX()`, `thrower.getY()`, `thrower.getZ()`
    /// (`:157`) — les **pieds**, donc un bloc sous [`Shot::spawn`] : `playSound` ne
    /// reçoit pas la position de la potion.
    pub sound_at: [f64; 3],
    /// `thrower.getSoundSource()` est une propriété du lanceur, laissée à l'appelant ;
    /// le volume, lui, est le littéral `1.0F` de la même ligne.
    pub sound_volume: f32,
    /// `0.8F + thrower.getRandom().nextFloat() * 0.4F` (`:157`).
    pub pitch: f32,
}

impl Shot {
    /// La distance horizontale de visée, celle dont l'arc dépend (`:165`).
    pub fn horizontal_distance(self) -> f64 {
        (self.aim[0] * self.aim[0] + self.aim[2] * self.aim[2]).sqrt()
    }
}

/// `throwPotionAt(...)` (`:149-169`), sans le monde ni la pile.
///
/// **Trois choses que Java fait et qu'on ne devinerait pas :**
///
/// 1. la potion naît **un bloc au-dessus des pieds** du lanceur (`:155`), mais la
///    visée se calcule depuis les **pieds** (`:162-164`) : le vecteur de visée ne part
///    donc pas de l'endroit où la potion apparaît. La potion vole un bloc plus haut
///    que la ligne visée, et retombe un bloc plus loin — le défaut est dans la
///    géométrie, pas dans une constante ;
/// 2. la composante verticale ajoute `0.2 × distance` (`:167`), où `distance` est la
///    distance **horizontale** : l'arc grandit avec la portée et ne dépend pas de la
///    hauteur. Une cible plus haute ne fait pas lever le jet, elle le fait lever plus
///    vite ;
/// 3. le mouvement de la cible (`:159`) est ajouté à `x` et `z` (`:162`, `:164`) mais
///    **pas** à `y` (`:163`) : une cible qui tombe est visée comme si elle ne tombait
///    pas.
///
/// `pitch_roll` est `thrower.getRandom().nextFloat()` — un fait, jamais un tirage :
/// le module ne possède pas de source d'aléa.
pub fn throw_at(
    thrower: [f64; 3],
    target: [f64; 3],
    target_eye_y: f64,
    target_movement: [f64; 3],
    power: f32,
    inaccuracy: f32,
    pitch_roll: f32,
) -> Shot {
    // `:162` — `target.getX() + movement.x - thrower.getX()`
    let x = target[0] + target_movement[0] - thrower[0];
    // `:163` — `target.getEyeY() - 1.1F - thrower.getY()`, et **pas** de mouvement.
    let y = target_eye_y - AIM_DROP.v() - thrower[1];
    // `:164`
    let z = target[2] + target_movement[2] - thrower[2];
    // `:165` — horizontale seulement.
    let distance = (x * x + z * z).sqrt();

    Shot {
        // `:155`
        spawn: [thrower[0], thrower[1] + SPAWN_RISE.v(), thrower[2]],
        // `:167` — `shoot(x, y + distance * 0.2, z, velocity, inaccuracy)`
        aim: [x, y + distance * ARC.v(), z],
        power,
        inaccuracy,
        // `:157` — le son part des pieds, pas de la potion.
        sound_at: thrower,
        sound_volume: WITCH_THROW_VOLUME.v() as f32,
        pitch: WITCH_THROW_PITCH.v() as f32 + pitch_roll * WITCH_THROW_PITCH_SPREAD.v() as f32,
    }
}

/// La longueur du vecteur de visée, pour un test et pour un lecteur.
///
/// Vanilla `shoot` normalise puis multiplie par `power` ; ce module ne rejoue pas
/// cette normalisation (c'est celle du moteur, et `arrow::speed` relit la même norme
/// côté flèche), il rend la direction telle que Java la passe.
pub fn aim_speed(shot: Shot) -> f64 {
    let [x, y, z] = shot.aim;
    (x * x + y * y + z * z).sqrt()
}
