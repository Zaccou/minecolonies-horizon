//! La flèche personnalisée : ce qu'elle emporte, ce qu'elle fait en touchant une
//! entité vivante, ce qu'elle laisse au bloc, et quand elle disparaît.
//!
//! Java de référence : `core/entity/other/CustomArrowEntity.java`, 191 lignes.
//!
//! **Sur un bloc, elle ne fait rien de particulier** : la classe ne surcharge pas
//! `onHitBlock`, ne casse rien, n'allume rien et ne pose rien. Ce qu'une flèche laisse
//! sur un bloc quand elle s'y plante n'est donc pas une règle du mod — et un appelant
//! qui cherche ici une surcharge du toucher de bloc ne la trouvera pas. Les quatre
//! lignes qui concernent le sol sont `shouldFall` (`:145-160`), lues par la chute, et
//! les deux compteurs de `tick` (`:177-187`).
//!
//! | Ce que Java décide | Valeur | Ligne |
//! | --- | --- | --- |
//! | durée de vol | 200 ticks (10 s), `>` | `:29`, `:177` |
//! | durée au sol | 40 ticks (2 s), `>` | `:34`, `:183` |
//! | inertie dans l'eau | `0.6` par défaut, réglable | `:44`, `:71-83` |
//! | dégâts | la valeur posée par l'IA, **pas** la vitesse | `:88-95`, `:120` |
//! | perce-armure | un `hurt` **avant** le coup vanilla, puis base remise à 0 | `:97-115` |
//! | rappel de touche | offert une fois, effacé s'il répond `true` | `:49`, `:121-124` |
//! | persistance | jamais sauvegardée, jetée au chargement | `:163-172` |
//! | chute | seulement si la boîte de 0,06 ne porte aucune collision | `:145-160` |
//!
//! **La règle qui fait exister cette classe** est une division. Vanilla
//! (`AbstractArrow.onHitEntity`) calcule `ceil(motion * baseDamage)` : plus la
//! flèche vole vite, plus elle frappe fort. MineColonies divise `baseDamage` par la
//! norme du mouvement **avant** cet appel (`:91-95`) puis le restaure (`:120`), donc
//! le produit retombe sur la valeur posée par l'IA. Une flèche de garde frappe
//! pareil qu'elle parte de trois blocs ou de trente.
//!
//! **Ce que ce fichier ne décide pas.** Le tir lui-même — `CombatUtils.shootArrow`
//! (`CombatUtils.java:80`) — et la valeur de base (posée par `RangeCombatAI` et
//! `RaiderRangedAI`) sont l'affaire de l'appelant : [`Arrow::set_base_damage`] la
//! reçoit, [`Blow`] la rend. Aucune lecture d'hôte, aucune horloge, aucun fichier :
//! tout ce qui suit est une fonction pure, ce qui est la condition pour que les
//! règles ci-dessus soient prouvables sans partie.
//!
//! **Trois règles vanilla dont ce fichier dépend, et qu'il ne peut pas citer par une
//! ligne** (le code de Minecraft n'est pas dans `minecolonies-src`) : le plafond
//! `ceil(clamp(…, 0, i32::MAX))`, la remise à zéro de `inGroundTime` hors du sol, et
//! l'exclusion du lanceur par `leftOwner`. Les trois sont nommées là où elles
//! servent, et `RAPPORT.md` §6 les liste comme non vérifiées.

use crate::entity_ai::threat::EntityId;
use crate::entity_ai::{Tuned, TunedF};

// ---------------------------------------------------------------------------
// 1. Les constantes de la classe, avec leur ligne
// ---------------------------------------------------------------------------

/// `MAX_LIVE_TIME` (`:29`) : `10 * 20` ticks, dix secondes de vol.
pub const MAX_LIVE_TIME: Tuned = Tuned::new(10 * 20, "core/entity/other/CustomArrowEntity.java:29");

/// `GROUND_LIVE_TIME` (`:34`) : `2 * 20` ticks plantée avant d'être jetée.
pub const GROUND_LIVE_TIME: Tuned =
    Tuned::new(2 * 20, "core/entity/other/CustomArrowEntity.java:34");

/// `waterInertia = 0.6f` (`:44`), la valeur que `getWaterInertia()` rend (`:71-74`).
///
/// C'est **aussi** la valeur de vanilla (`AbstractArrow.getWaterInertia`), donc le
/// champ ne change rien tant que personne ne l'écrit : le seul écrivain de ce mod est
/// `RaiderRangedAI.java:109`, qui pose `0.99f` pour un raider qui nage.
pub const DEFAULT_WATER_INERTIA: TunedF =
    TunedF::new(0.6, "core/entity/other/CustomArrowEntity.java:44");

/// `0.06D` (`:150`) : la boîte ponctuelle gonflée autour de la position pour la
/// question de la chute.
pub const FALL_INFLATE: TunedF =
    TunedF::new(0.06, "core/entity/other/CustomArrowEntity.java:150");

/// La taille de la boîte de l'entité, `.sized(0.5F, 0.5F)`, largeur **et** hauteur
/// (`apiimp/initializer/EntityInitializer.java:193` pour `firearrow`, `:200` pour
/// `mcnormalarrow`).
pub const ARROW_SIZE: TunedF = TunedF::new(0.5, "apiimp/initializer/EntityInitializer.java:193");

/// Le `damage_type` que porte `level.damageSources().arrow(flèche, lanceur)` : le
/// `DamageTypes.ARROW` de vanilla, épelé `minecraft:arrow`.
///
/// **Dérivé, pas mesuré** : le registre de vanilla n'est pas dans cet arbre. La
/// valeur n'est pas comparée ici, elle est passée à `entity_hurt`, dont la doc
/// (`host/entities.rs:693-704`) dit `false … for an unregistered damage type` : une
/// faute de frappe est donc **refusée** par le moteur au lieu de frapper en silence,
/// et le refus remonte à l'appelant.
pub const ARROW_DAMAGE_TYPE: &str = "minecraft:arrow";

/// Le plafond du `clamp` de vanilla, `2.147483647E9D` — `i32::MAX` en `double`.
///
/// Écrit une fois ici parce que [`arrow_damage`] le réclame ; aucun nombre du mod ne
/// l'atteint (le maximum observé est `10` pour un raider volant,
/// `RaiderRangedAI.java:117`).
pub const DAMAGE_CAP: f64 = i32::MAX as f64;

// ---------------------------------------------------------------------------
// 2. Les dégâts : la division qui annule la vitesse
// ---------------------------------------------------------------------------

/// La norme du mouvement telle que Java la lit, `(float) getDeltaMovement().length()`
/// (`:91`).
///
/// Le transtypage en `f32` **n'est pas cosmétique** : une vitesse de `1e-50` devient
/// `0.0f`, donc `if (f != 0)` (`:92`) prend la branche « pas de division ». La rendre
/// en `f32` garde cette frontière au même endroit que Java.
pub fn speed(motion: f64) -> f32 {
    motion as f32
}

/// La valeur passée à `setBaseDamage` quand la flèche touche (`:94`) : la base
/// divisée par la vitesse, ou la base telle quelle à l'arrêt (`:92`).
pub fn compensated_base(motion: f64, base_damage: f64) -> f64 {
    let f = speed(motion);
    if f == 0.0 {
        return base_damage;
    }
    base_damage / f as f64
}

/// L'arithmétique de vanilla `AbstractArrow.onHitEntity`, seule : la base qu'elle
/// trouve, multipliée par la vitesse, plafonnée et arrondie au supérieur.
///
/// `ceil(clamp(f * base, 0.0, i32::MAX))`. Une flèche de base 10 à la vitesse 4 rend
/// donc 40 : c'est exactement ce que [`CustomArrowEntity`] annule.
pub fn arrow_damage(motion: f64, base_damage: f64) -> i32 {
    let f = speed(motion) as f64;
    let product = f * base_damage;
    if product.is_nan() {
        // `(int) Math.ceil(NaN)` vaut 0 en Java : le transtypage jette le NaN.
        return 0;
    }
    product.clamp(0.0, DAMAGE_CAP).ceil() as i32
}

/// Le coup que la flèche personnalisée porte réellement : les deux fonctions
/// ci-dessus, dans l'ordre de Java.
///
/// `ceil(vitesse * (base / vitesse))`, qui vaut la base — aux arrondis de `f64` près,
/// que ce port ne prétend pas annuler (voir le test
/// `the_compensation_gives_back_the_damage_the_ai_set`).
pub fn compensated_damage(motion: f64, base_damage: f64) -> i32 {
    arrow_damage(motion, compensated_base(motion, base_damage))
}

// ---------------------------------------------------------------------------
// 3. Qui est touché, et par quel coup
// ---------------------------------------------------------------------------

/// Ce que `traceResult.getEntity()` est, autant que `:100` le demande.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the one `instanceof` the method makes
pub enum Target {
    /// `player instanceof Player` (`:100`).
    Player(EntityId),
    /// Tout le reste : un citoyen, un raider, un monstre vanilla, un animal.
    Other(EntityId),
}

impl Target {
    /// L'entité touchée, quelle que soit sa classe.
    pub const fn id(self) -> EntityId {
        match self {
            Target::Player(id) | Target::Other(id) => id,
        }
    }

    /// Le `instanceof Player` de `:100`.
    pub const fn is_player(self) -> bool {
        matches!(self, Target::Player(_))
    }
}

/// `level.damageSources().arrow(...)` (`:104-111`), réduit à ce que le port sait
/// transmettre : un type de dégât et les deux entités de la source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two branches of the `if (shooter == null)`
pub enum ArrowSource {
    /// `arrow(this, this)` — pas de lanceur (`:106`).
    TheArrowItself,
    /// `arrow(this, shooter)` (`:110`).
    Shooter(EntityId),
}

impl ArrowSource {
    /// Les trois arguments d'`entity_hurt` (`host/entities.rs:693-704`) : le type de
    /// dégât, l'entité **directe** (la flèche) et celle qui **cause** (le lanceur, ou
    /// la flèche quand il n'y en a pas).
    ///
    /// `direct` est la flèche dans les deux cas, comme `DamageSources.arrow` la pose :
    /// c'est elle que le moteur nomme dans le message de mort d'un tir.
    pub const fn hurt_arguments(self, arrow: EntityId) -> (&'static str, EntityId, EntityId) {
        match self {
            ArrowSource::Shooter(shooter) => (ARROW_DAMAGE_TYPE, arrow, shooter),
            ArrowSource::TheArrowItself => (ARROW_DAMAGE_TYPE, arrow, arrow),
        }
    }

    /// La ligne de la branche.
    pub const fn source(self) -> &'static str {
        match self {
            ArrowSource::TheArrowItself => "CustomArrowEntity.java:106",
            ArrowSource::Shooter(_) => "CustomArrowEntity.java:110",
        }
    }
}

/// Le `hurt` que la branche perce-armure applique **avant** le coup vanilla
/// (`:112`).
#[derive(Clone, Copy, Debug, PartialEq)]
// not Eq: `amount` is a float, as `(float) getBaseDamage()` makes it
pub struct Pierce {
    /// La cible — un joueur, seule classe que la branche accepte (`:100`).
    pub target: EntityId,
    /// `(float) getBaseDamage()` (`:112`) — la base **réduite**, pas celle de l'IA :
    /// la division de `:94` a déjà eu lieu.
    pub amount: f32,
    /// La source qui l'accompagne (`:104-111`).
    pub source: ArrowSource,
}

/// Le rappel de touche, tel que `onHitCallback.test(traceResult)` le reçoit (`:121`).
///
/// Java lui passe l'`EntityHitResult` entier ; le port ne garde que ce que le seul
/// écrivain réel du rappel lit : `RangeCombatAI.java:291-306` demande
/// `entityRayTraceResult.getEntity()` et `arrow.getBaseDamage()`.
#[derive(Clone, Copy, Debug, PartialEq)]
// not Eq: `base_damage` is a float
pub struct Callback {
    /// `traceResult.getEntity()`.
    pub target: EntityId,
    /// `arrow.getBaseDamage()` **à ce moment-là**, donc la valeur restaurée (`:120`
    /// précède `:121`) : le rappel voit les dégâts de l'IA, pas ceux de la vitesse.
    pub base_damage: f64,
}

/// Ce que `onHitEntity` a décidé, dans l'ordre où Java l'applique.
#[derive(Clone, Copy, Debug, PartialEq)]
// not Eq: `restored` and `Pierce::amount` are floats
pub struct Blow {
    /// La cible.
    pub target: EntityId,
    /// Le `hurt` de la branche perce-armure (`:112-113`), appliqué **en premier**.
    pub pierce: Option<Pierce>,
    /// Ce que `super.onHitEntity(traceResult)` applique (`:117`) une fois la base
    /// réduite — `0` quand la branche perce-armure vient de vider la base.
    pub damage: i32,
    /// La base que Java remet en place après coup (`:120`).
    pub restored: f64,
    /// Le rappel offert à ce toucher (`:121`), s'il y en a un d'armé.
    pub callback: Option<Callback>,
}

impl Blow {
    /// L'ordre d'application, nommé : le perce-armure d'abord, le coup vanilla
    /// ensuite. Rend `false` quand rien ne frappe (les deux à zéro).
    pub fn lands(self) -> bool {
        self.pierce.is_some() || self.damage > 0
    }
}

// ---------------------------------------------------------------------------
// 4. La disparition
// ---------------------------------------------------------------------------

/// Pourquoi `tick()` jette la flèche (`:177-187`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two `if` of the method, and nothing else
pub enum Expiry {
    /// `this.tickCount > MAX_LIVE_TIME` (`:177`) — strictement au-delà de 200.
    TooOld {
        /// Le compteur au moment du refus.
        tick_count: i32,
    },
    /// `this.inGroundTime > GROUND_LIVE_TIME` (`:183`) — strictement au-delà de 40.
    Stuck {
        /// Le compteur de sol au moment du refus.
        in_ground_time: i32,
    },
}

impl Expiry {
    /// Le nom du refus, pour un journal ou un test.
    pub const fn name(self) -> &'static str {
        match self {
            Expiry::TooOld { .. } => "entity_other.arrow.too_old",
            Expiry::Stuck { .. } => "entity_other.arrow.stuck",
        }
    }

    /// La ligne Java qui le décide.
    pub const fn source(self) -> &'static str {
        match self {
            Expiry::TooOld { .. } => "CustomArrowEntity.java:177",
            Expiry::Stuck { .. } => "CustomArrowEntity.java:183",
        }
    }
}

/// Ce qu'un tick a fait de la flèche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the method either removes it or delegates
pub enum Tick {
    /// Rien à jeter : Java appelle `super.tick()` (`:189`).
    Ticked,
    /// `remove(RemovalReason.DISCARDED)` (`:179`, `:185`) — `super.tick()` n'est
    /// **pas** appelé.
    Removed(Expiry),
}

/// L'ordre des deux tests de `tick()` (`:177`, `:183`) : la durée de vie d'abord, le
/// temps au sol ensuite.
///
/// Les deux comparaisons sont **strictes** (`>`) : à 200 et à 40 la flèche vit encore.
pub fn expiry(tick_count: i32, ground_time: i32) -> Option<Expiry> {
    if tick_count > MAX_LIVE_TIME.v() as i32 {
        return Some(Expiry::TooOld { tick_count });
    }
    if ground_time > GROUND_LIVE_TIME.v() as i32 {
        return Some(Expiry::Stuck {
            in_ground_time: ground_time,
        });
    }
    None
}

// ---------------------------------------------------------------------------
// 5. La flèche elle-même
// ---------------------------------------------------------------------------

/// L'état que `CustomArrowEntity` porte d'un tick à l'autre, plus les deux compteurs
/// que le moteur tient en Java et que ce port tient ici.
///
/// **Les deux compteurs sont au port parce que le port n'a pas de moteur.** En Java
/// c'est `Entity.tickCount` et `AbstractArrow.inGroundTime` que `super.tick()`
/// incrémente, donc l'override les lit **avant** leur incrément du tick courant :
/// [`Arrow::tick`] fait pareil (test d'abord, incrément ensuite), ce qui place la
/// disparition au même appel que Java.
#[derive(Clone, Copy, Debug, PartialEq)]
// not Eq: `water_inertia` and `base_damage` are floats
pub struct Arrow {
    /// `getOwner()` — le lanceur, ou aucun.
    owner: Option<EntityId>,
    /// `baseDamage` de vanilla, que l'IA pose avant le tir.
    base_damage: f64,
    /// `armorPiercePlayer` (`:39`), faux au départ.
    pierce: bool,
    /// `waterInertia` (`:44`).
    water_inertia: f64,
    /// `onHitCallback != null` (`:49`).
    callback: bool,
    /// `Entity.tickCount`, tenu par `super.tick()` en Java.
    tick_count: i32,
    /// `AbstractArrow.inGroundTime`, tenu par `super.tick()` en Java.
    ground_time: i32,
}

impl Arrow {
    /// Une flèche neuve : aucun perce-armure, aucune touche retenue, l'inertie de
    /// vanilla, les deux compteurs à zéro et la base que l'IA donnera.
    pub fn new(owner: Option<EntityId>, base_damage: f64) -> Arrow {
        Arrow {
            owner,
            base_damage,
            pierce: false,
            water_inertia: DEFAULT_WATER_INERTIA.v(),
            callback: false,
            tick_count: 0,
            ground_time: 0,
        }
    }

    /// `getOwner()`.
    pub const fn owner(self) -> Option<EntityId> {
        self.owner
    }

    /// `getBaseDamage()`, la valeur courante.
    pub const fn base_damage(self) -> f64 {
        self.base_damage
    }

    /// `setBaseDamage`, ce que `RangeCombatAI.java:218` et `RaiderRangedAI.java:112`
    /// appellent avant de tirer.
    pub fn set_base_damage(&mut self, damage: f64) {
        self.base_damage = damage;
    }

    /// `getWaterInertia()` (`:71-74`).
    pub const fn water_inertia(self) -> f64 {
        self.water_inertia
    }

    /// `setWaterInertia` (`:80-83`). Aucun contrôle : Java n'en fait pas, et
    /// `RaiderRangedAI.java:109` pose `0.99f` sans autre forme de procès.
    pub fn set_water_inertia(&mut self, inertia: f64) {
        self.water_inertia = inertia;
    }

    /// `armorPiercePlayer`.
    pub const fn pierces_players(self) -> bool {
        self.pierce
    }

    /// `setPlayerArmorPierce()` (`:140-143`).
    ///
    /// **La méthode ne prend aucun argument** : il n'y a pas de `setPlayerArmorPierce
    /// (false)` dans Java, donc le drapeau ne s'éteint jamais. Le port n'en invente
    /// pas — un appelant qui veut l'éteindre construit une autre flèche.
    pub fn set_player_armor_pierce(&mut self) {
        self.pierce = true;
    }

    /// Une touche est-elle retenue ? (`:49`)
    pub const fn callback_armed(self) -> bool {
        self.callback
    }

    /// `setOnHitCallback` (`:132-135`), que `RangeCombatAI.java:291` appelle quand la
    /// recherche `ARCHER_USE_ARROWS` a trouvé une flèche à consommer.
    pub fn set_on_hit_callback(&mut self) {
        self.callback = true;
    }

    /// `if (onHitCallback != null && onHitCallback.test(traceResult))
    /// onHitCallback = null;` (`:121-124`).
    ///
    /// Le rappel répond `true` **ou** `false` : seul le `true` l'efface. Un rappel qui
    /// répond `false` est donc offert au toucher suivant — c'est ainsi que Java le
    /// laisse, y compris quand le rappel n'a rien pu faire (plus de flèche dans
    /// l'inventaire, `RangeCombatAI.java:293-296`).
    pub fn answer_callback(&mut self, fired: bool) {
        if fired {
            self.callback = false;
        }
    }

    /// Les deux compteurs, tels que le moteur les tient.
    pub const fn counters(self) -> (i32, i32) {
        (self.tick_count, self.ground_time)
    }

    /// Un tick, dans l'ordre de Java : [`expiry`] d'abord (`:177`, `:183`), puis
    /// l'incrément que `super.tick()` fait, puis le reste du tick.
    ///
    /// `in_ground` est `this.inGround` (`:148`). Le compteur de sol repart à zéro dès
    /// que la flèche quitte le sol : c'est `AbstractArrow.tick()` (`this.inGroundTime =
    /// 0` dans la branche `else`), règle vanilla que ce fichier ne peut pas citer par
    /// une ligne.
    pub fn tick(&mut self, in_ground: bool) -> Tick {
        if let Some(why) = expiry(self.tick_count, self.ground_time) {
            return Tick::Removed(why);
        }
        self.tick_count += 1;
        if in_ground {
            self.ground_time += 1;
        } else {
            self.ground_time = 0;
        }
        Tick::Ticked
    }

    /// `onHitEntity(traceResult)` (`:85-125`), sans le `super`.
    ///
    /// Cinq étapes, dans cet ordre :
    /// 1. la base d'avant (`:88`) ;
    /// 2. la base réduite par la vitesse (`:91-95`) ;
    /// 3. si le drapeau est posé **et** que la cible est un joueur, un `hurt` direct,
    ///    puis la base mise à zéro (`:97-115`) ;
    /// 4. le coup vanilla, calculé sur la base du moment (`:117`) ;
    /// 5. la base restaurée (`:120`), puis le rappel offert (`:121`).
    ///
    /// **Le point 5 est ce qui rend le rappel exact** : `RangeCombatAI.java:303` lit
    /// `arrow.getBaseDamage()` dans le rappel, et c'est la valeur restaurée qu'il
    /// trouve.
    pub fn on_hit_entity(&mut self, target: Target, motion: f64) -> Blow {
        let previous = self.base_damage;
        self.base_damage = compensated_base(motion, previous);

        let mut pierce = None;
        if self.pierce {
            if let Target::Player(id) = target {
                let source = match self.owner {
                    Some(shooter) => ArrowSource::Shooter(shooter),
                    None => ArrowSource::TheArrowItself,
                };
                pierce = Some(Pierce {
                    target: id,
                    amount: self.base_damage as f32,
                    source,
                });
                self.base_damage = 0.0;
            }
        }

        let damage = arrow_damage(motion, self.base_damage);
        self.base_damage = previous;

        let callback = if self.callback {
            Some(Callback {
                target: target.id(),
                base_damage: previous,
            })
        } else {
            None
        };

        Blow {
            target: target.id(),
            pierce,
            damage,
            restored: previous,
            callback,
        }
    }

    /// `shouldFall()` (`:145-160`).
    ///
    /// Java refait la question de vanilla avec `getBlockCollisions(null, boîte)` :
    /// une seule collision non vide dans la boîte de 0,06 autour de la position
    /// **interdit** la chute. Une flèche plantée dans une face de bloc ne retombe donc
    /// pas, et c'est [`GROUND_LIVE_TIME`] qui la jette.
    ///
    /// `box_holds_a_collision` est la réponse de l'appelant à
    /// `level.getBlockCollisions(null, aabb)` — la seule chose que ce fichier ne peut
    /// pas lire.
    pub fn should_fall(in_ground: bool, box_holds_a_collision: bool) -> bool {
        in_ground && !box_holds_a_collision
    }

    /// La boîte que `shouldFall` interroge (`:150`) : un point à la position de la
    /// flèche, gonflé de [`FALL_INFLATE`] sur les six faces.
    pub fn fall_box(position: [f64; 3]) -> [[f64; 3]; 2] {
        let inflate = FALL_INFLATE.v();
        [
            [
                position[0] - inflate,
                position[1] - inflate,
                position[2] - inflate,
            ],
            [
                position[0] + inflate,
                position[1] + inflate,
                position[2] + inflate,
            ],
        ]
    }

    /// La même boîte dans la forme que l'hôte attend :
    /// `[min_x, min_y, min_z, max_x, max_y, max_z]`.
    ///
    /// C'est l'argument de `level_has_collisions` (`host/levels.rs:698`), dont la doc
    /// dit exactement la question de Java : « the block half of
    /// `CollisionGetter.noCollision(aabb)`, negated ». Le fait
    /// `box_holds_a_collision` de [`Arrow::should_fall`] est donc **lisible** — la
    /// moitié du travail que Java confie à `getBlockCollisions(null, aabb)`.
    pub fn fall_aabb(position: [f64; 3]) -> [f64; 6] {
        let [min, max] = Arrow::fall_box(position);
        [min[0], min[1], min[2], max[0], max[1], max[2]]
    }
}

// ---------------------------------------------------------------------------
// 6. La persistance : deux `return` qui disent non
// ---------------------------------------------------------------------------

/// `save(CompoundTag nbt)` (`:163-166`) — `return false`, donc rien n'est écrit : une
/// flèche personnalisée ne survit pas à un rechargement.
///
/// `false` n'est pas « je n'ai rien à sauver » : c'est « ne me sauvegarde pas ».
/// L'entité existe pour quelques secondes et le mod ne veut pas de ces lignes dans la
/// sauvegarde d'un monde.
pub const fn saves() -> bool {
    false
}

/// `load(CompoundTag nbt)` (`:168-172`) — `discard()`.
///
/// Le pendant du `false` ci-dessus : si une sauvegarde en contient une quand même
/// (une entité forcée, un monde écrit par une version antérieure), le chargement la
/// jette au lieu de la faire réapparaître plantée dans un bloc.
pub const fn discards_on_load() -> bool {
    true
}
