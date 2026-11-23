# MANQUANT — ce que le SDK ne sait pas exprimer pour le cheval de cavalerie

Mesuré le 23/11/2026 sur `.horizon/sdk/api/crates/` (SDK `4dc6455d4a67`, arbre
`horizon-f`) et sur `src/` du port. Chaque entrée dit **ce que je voulais faire**, la
mesure qui l'interdit, **la signature exacte** de la primitive qui fermerait le trou,
et ce que le port fait à la place. Rien n'est contourné en silence : quand une règle
du Java n'était pas exprimable, elle n'est pas dans le code, elle est ici.

**Ce qui n'est PAS dans ce fichier, et qui a été vérifié présent.** Une liste de
manques n'a de valeur que si elle exclut ce qui existe :

| Besoin du Java | Primitive, déjà là |
| --- | --- |
| `startRiding(targetMount, true)` (`EntityAICavalry.java:252`) | `entity_start_riding(EntityRef, EntityRef, bool)` — `host/entities.rs:888` |
| `getPassengers().forEach(stopRiding)` (`:530-533`) | `entity_eject_passengers(EntityRef)` — `host/entities.rs:900` |
| `getPassengers()`, `getFirstPassenger()` (`:341`, `:346`) | `entity_passengers` — `host/entities.rs:381` |
| `getControllingPassenger()` (`:535`) | `entity_controlling_passenger` — `host/entities.rs:401` |
| `dropLeash(true, false)` (`:397`) | `entity_detach_leash(EntityRef, bool)` — `host/entities.rs:921` |
| `setLeashedTo(entity, true)` (`:744`) | `entity_leash_to(EntityRef, EntityRef)` — `host/entities.rs:908` |
| `getLeashHolder()` (`:364`) | `entity_leash_holder` — `host/entities.rs:436` |
| `setPersistenceRequired()` (`:728`) | `mob_set_persistence_required(MobRef)` — `host/mobs.rs:413` |
| `setBaseValue` sur les trois attributs (`:706`, `:712`, `:718`) | `living_set_attribute_base(LivingRef, &str, f64)` — `host/living.rs:521` |
| `addPermanentModifier` / `removeModifier` (`:808-822`) | `living_add_attribute_modifier(…, ModifierLifetime::Permanent)`, `living_remove_attribute_modifier` — `host/living.rs:485`, `:510` |
| `getHealth()` / `setHealth()` (`:722`, `:824`) | `living_health` / `living_set_health` — `host/living.rs:102`, `:436` |
| `isTamed()` (`:671`) | `living_is_tamed` — `host/living.rs:209` |
| `hasCustomName()` / `setCustomName()` (`:675`, `:739`) | `entity_custom_name`-family — `host/entities.rs:147-160`, `:597` |
| `canMate(Animal)` (`:491-505`) | le hook `entity_breed` — `hooks/entity_breed.rs` |
| `hurt(DamageSource, float)` (`:850-894`) | `living_damage_pre` (NeoForge `LivingDamageEvent.Pre`) — `hooks/living_damage_pre.rs:23-30` |
| le `tick()` de la bête (`:511-576`) | `entity_tick_post` — `hooks/entity_tick_post.rs:9-15` |
| les six clés d'`AnimalData` et son registre | `crate::manager_03::animal` **du port** — `KEY_*`, `Entry`, `Registry` |
| `Uuid` tel que NBT l'écrit | `crate::manager_03::animal::Uuid` (`= [i32; 4]`, `write` en `Tag::IntArray`) |
| l'IA de buts maison (`:186-200`) | `EntityPart::register_goals`, `Goal`, `GoalContext` — `entity/goals.rs:1-80`, `:156-273` ; `mob_add_goal` — `host/mobs.rs:273` |

Sept manques restent, et deux d'entre eux coûtent une règle entière.

---

## M-1 — `Entity.setMaxUpStep(float)` n'existe pas

**Ce que je voulais faire.** Poser la marche de la bête à **1,1** au constructeur
(`CavalryHorseEntity.java:161`, `this.setMaxUpStep(1.1F)`) et la reposer après
conversion (`:720`, `cav.setMaxUpStep(1.1F)`).

**La mesure.** `grep -rn "up_step\|maxUpStep\|step_height"` sur
`crates/horizon-mod-vocab/src` et `crates/horizon-mod-api/src` : **aucun résultat**.
Ni `LivingRef`, ni `MobRef`, ni `UnspawnedMobEdits` ne portent la hauteur de marche.

**La primitive qui fermerait le trou.**

```rust
// crates/horizon-mod-vocab/src/host/living.rs, sur LivingHost (mut)
fn living_set_max_up_step(&mut self, living: LivingRef, step: f32) -> bool;
// `Entity.setMaxUpStep` : faux sur un client, une poignée périmée, ou une valeur
// non finie ; vrai quand la valeur est posée.
```

**Ce que le port fait.** [`super::spec::MAX_UP_STEP`] porte `1.1` avec sa ligne, et
`from_vanilla` le documente, mais la valeur n'est écrite nulle part : la bête monte la
marche de son type. Un cheval vanilla monte déjà un bloc plein, donc la différence ne
se voit que sur une marche entre 1,0 et 1,1 (une dalle + un escalier), pas sur un
bloc.

---

## M-2 — `Entity.convertTo(EntityType, boolean)` n'existe pas

**Ce que je voulais faire.** `createFromVanilla` (`:699`) :
`vanilla.convertTo(ModEntities.CAVALRY_HORSE, true)` — remplacer une entité vivante
par une autre, en gardant son identité et ses passagers.

**La mesure.** `grep -rn "replace_entity\|convert_to\|entity_convert"` sur
`crates/horizon-mod-vocab/src` et `crates/horizon-mod-api/src` : **aucun résultat**.
Ce qui existe retire sans remplacer (`EntityRef::discard`, `native_kill_mob`) ou
ajoute à côté (`entity_spawn`).

**La primitive qui fermerait le trou.**

```rust
// crates/horizon-mod-vocab/src/host/entities.rs, sur EntitiesHost (mut)
fn entity_convert_to(
    &mut self,
    entity: EntityRef,
    kind: &str,        // l'identifiant du type cible, `minecolonies:cavalry_horse`
    keep_data: bool,   // le second argument de `convertTo` : oui, Java passe `true`
) -> Option<EntityRef>; // None = le type cible refuse l'entité (Java : `convertTo` rend null)
```

**Ce que le port fait.** [`super::transitions::from_vanilla`] **calcule** tout ce que
`createFromVanilla` copie — santé × 1,25, vitesse × 1,25, saut 0,7, plafond de santé,
colonie, identifiant, compte à rebours — et rend un [`super::CavalryHorse`]. Il ne
remplace aucune entité : l'appelant qui a une entité vanilla en main doit la retirer
lui-même et faire apparaître la bête, ce qui **perd l'identité** (et donc, au premier
enregistrement, fait retirer la bête par `AnimalManager.java:89-91` si elle prétend à
un enregistrement qui porte un autre UUID). C'est le manque le plus coûteux du lot :
le flux du palefrenier (`EntityAIWorkStablemaster.java:281`) ne peut pas être
terminé.

---

## M-3 — `AttributeModifier` identifie par `Identifier`, Java par un `String`

**Ce que je voulais faire.** `needsHealthTraining` (`:777-783`) et
`applyHealthTraining` (`:808-822`) comparent et posent un modificateur **nommé**
`"minecolonies.mount_health_research"` (`:112`) :
`AttributeModifier.getName().equals(MOUNT_HEALTH_RESEARCH_MODIFIER)`.

**La mesure.** `entity/types.rs:229-242` : `pub struct AttributeModifier { pub id:
Identifier, pub amount: f64, pub operation: AttributeOperation }` — **pas de `name`**,
et `host/living.rs:485` (`living_add_attribute_modifier`) l'écrit tel quel. En 1.20.1
`AttributeModifier` porte les deux (`UUID id`, `String name`) ; le SDK n'en garde
qu'un, et c'est l'identifiant.

**La primitive qui fermerait le trou.**

```rust
// crates/horizon-mod-vocab/src/entity/types.rs
impl AttributeModifier {
    /// Le nom que `AttributeModifier.getName` rend côté 1.20.1. `None` pour un
    /// modificateur construit par `new` (le SDK n'en a pas).
    pub fn name(&self) -> Option<&str>;
    /// Construit comme le Java : un identifiant unique **et** un nom lisible.
    pub fn new_named(id: Identifier, name: &str, amount: f64, operation: AttributeOperation) -> Self;
}
```

**Ce que le port fait.** [`super::state::CavalryHorse::modifiers`] est une liste de
`crate::util::attributes::Modifier` — `{ name: String, amount: f64 }` — donc la
comparaison de `needs_health_training` se fait **sur la chaîne de Java** et reste
exacte. Ce qui est perdu est l'**écriture** : `living_add_attribute_modifier` ne
saurait pas reproduire le nom, et un rechargement qui relit les modificateurs de
l'attribut (`living_attribute_modifiers`) ne les reconnaîtrait pas — la bête
ré-appliquerait le bonus à chaque fois et doublerait sa santé maximale à chaque
sauvegarde. Tant que M-3 est ouvert, le port ne conseille pas de brancher
`apply_health_training` sur l'attribut.

---

## M-4 — Aucune requête « ce type de dégât est-il dans ce tag ? »

**Ce que je voulais faire.** `hurt` (`:862-876`) lit **trois** appartenances :
`DamageTypeTags.IS_EXPLOSION` et `IS_PROJECTILE` (vanilla) et
`DamageSourceKeys.STUCK_DAMAGE` (le tag maison, `DamageSourceKeys.java:12`). Les trois
changent le résultat : `.30f` pour un creeper, `0.0` pour l'enlisement, `1,2` pour un
tir.

**La mesure.** Le hook donne le type :
`HurtSource { damage_type: &str, causing: i32, direct: i32, position: … }`
(`entity/health.rs:191-201`) et `living_damage_pre` le porte
(`hooks/living_damage_pre.rs:23-30`). Ce qui n'existe pas est la **requête de tag** :
`grep -rn "is_projectile\|is_explosion\|damage_type_tag"` sur `crates/` → **aucun
résultat**. Un mod ne peut donc tester que des noms de type écrits en dur
(`minecraft:arrow`, `minecraft:mob_attack`…), ce qui manque tout ce qu'un datapack ou
un autre mod ajoute au tag.

**La primitive qui fermerait le trou.**

```rust
// crates/horizon-mod-vocab/src/host/entities.rs (ou living.rs), en lecture
/// `DamageTypeTags`/`DamageType.is(TagKey<DamageType>)` : le type `damage_type`
/// appartient-il au tag `tag` (`minecraft:is_projectile`, `minecolonies:stuckdamage`) ?
/// None sur une poignée de niveau périmée ou un identifiant inconnu.
fn damage_type_in_tag(&self, damage_type: &str, tag: &str) -> Option<bool>;
```

**Ce que le port fait.** [`super::spec::Blow`] porte les **quatre réponses** en
booléens (`explosion`, `creeper`, `stuck`, `projectile`) : l'appelant les obtient comme
il peut, et la règle d'ordre et de multiplication
([`super::spec::Blow::after_tags`]) est testée sans tag. C'est le bon découpage — la
règle est portée — mais rien dans le SDK ne produit ces quatre booléens depuis une
`DamageSource`, donc le branchement reste à faire quand M-4 sera fermé.

---

## M-5 — L'assise du cavalier (`getPassengersRidingOffset`) est côté client

**Ce que je voulais faire.** Baisser le siège de 0,40 sous l'origine du passager
(`:99`, `:444-451`) pour que les pieds du cavalier tombent sur la selle.

**La mesure.** Aucune API ne touche le décalage d'assise : `grep -rn "riding_offset"
crates/horizon-mod-vocab/src` → aucun résultat, et les hooks client (`arm_pose_transform`,
`add_section_geometry`) travaillent sur des poses de modèle, pas sur le siège d'une
entité.

**La primitive qui fermerait le trou.**

```rust
// côté client, sur EntityModelHost (à créer) — la valeur est lue par le rendu
fn entity_set_passengers_riding_offset(&mut self, entity: EntityRef, offset: f64) -> bool;
```

**Ce que le port fait.** [`super::spec::riding_offset`] porte l'arithmétique
(`vanilla - 0.40`) et son test ; la valeur `vanilla` n'est pas dans ce dépôt (elle
appartient au modèle du cheval), donc le port ne la calcule pas.

---

## M-6 — Les données de cheval (`Variant`, `Temper`, `OwnerUUID`) ne s'écrivent pas

**Ce que je voulais faire.** `createFromVanilla` recopie `setVariant` (`:733`),
`setTemper` (`:727`), `setOwnerUUID` (`:726`) et `setTamed` (`:725`).

**La mesure.** `grep -rn "fn .*temper\|fn .*variant\|fn .*owner_uuid"` sur
`host/living.rs` et `host/mobs.rs` : **aucun résultat**. `living_is_tamed`
(`:209`) lit le dressage mais ne l'écrit pas — seul le hook `animal_tame` le peut,
et il répond à un événement, pas à un appel.

**La primitive qui fermerait le trou.**

```rust
// crates/horizon-mod-vocab/src/host/mobs.rs, sur MobsHost (mut)
/// `Horse.setVariant`, `AbstractHorse.setTemper`, `TamableAnimal.setOwnerUUID`,
/// `setTamed` : les quatre faits qu'un cheval porte dans son propre NBT.
fn mob_set_horse_data(
    &mut self,
    mob: MobRef,
    coat: u8,          // `Variant.getRegistryName`-free : l'index de robe
    markings: u8,      // l'index de marques
    temper: i32,
    owner: Option<Uuid>, // `[i32; 4]`, la forme que `manager_03::animal` emploie
) -> bool;
```

**Ce que le port fait.** [`super::transitions::VanillaHorse`] et
[`super::transitions::SpawnedFlags`] **nomment** les quatre faits et les rendent à
l'appelant ; aucun n'est écrit sur une entité. Une bête convertie perd donc sa robe,
ses marques, son tempérament et son propriétaire — ce que M-2 règlerait aussi, parce
que `convertTo` les garde.

---

## M-7 — Les options de chemin (`PathingOptions`) n'ont pas d'équivalent

**Ce que je voulais faire.** `createNavigation` (`:470-485`) pose **dix** réglages sur
le chemin de la bête, et `configureMountedPathing` (`:166-171`) en repose trois sur la
copie que le métier du cavalier utilise :
`MinecoloniesAdvancedPathNavigate.getOptionsForPathJob` (`:362-382`).
[`super::spec::PathingProfile`] porte les dix champs, leurs deux valeurs, et le fait
qu'elles se contredisent sur les portes.

**La mesure.** Le SDK a de quoi **suivre** un chemin — `GoalContext::move_to`,
`move_to_path`, `stop_navigation` (`entity/goals.rs:242-262`) — mais aucun réglage de
chemin : `grep -rn "PathingOptions\|path_options\|enter_gates\|can_open_doors"` sur
`crates/horizon-mod-vocab/src` → **aucun résultat**. Un but ne peut pas dire « ce
mob passe les clôtures mais pas les portes, ne traverse pas un danger, nage, ne grimpe
pas en marchant ».

**La primitive qui fermerait le trou.**

```rust
// crates/horizon-mod-vocab/src/entity/goals.rs, dans `GoalContext`
/// `PathingOptions` : les dix champs que `CavalryHorseEntity` pose, plus les trois
/// que le métier monte. Rend false hors du tick d'un but.
fn pathing_options(&mut self) -> Option<&mut PathingOptions>;

pub struct PathingOptions {
    pub enter_gates: bool,
    pub enter_doors: bool,
    pub can_open_doors: bool,
    pub drop_cost: f64,
    pub jump_cost: f64,
    pub pass_danger: bool,
    pub can_swim: bool,
    pub can_climb_advanced: bool,
    pub can_float: bool,
    pub turn_penalty: f32,
}
```

**Ce que le port fait.** [`super::spec::PathingProfile::navigation`] et
`::mounted` portent les deux profils et leur test ; rien ne les applique. Une bête
montée ne peut donc pas, aujourd'hui, passer une clôture là où Java la fait passer, ni
refuser une porte.

---

## Ce que le port n'a **pas** fait, sans que ce soit un manque du SDK

- **Les deux buts maison** (`ReturnToStableGoal` 378 lignes, `CavalryStrollGoal` 130) :
  le SDK les héberge (`entity/goals.rs`), mais une `TickingTransition` à cadence
  variable (`PATH_REFRESH_TICK_RATE = 10`, `LOOKUP_TICK_RATE = 20`) et un état interne
  à cinq phases (`INIT → WALK_TO_STABLE → FIND_STALL → WALK_TO_STALL → DONE`) sont un
  objet à écrire, pas une décision à porter. Ce module porte leurs **décisions**
  (`wants_to_return_home`, `is_free_to_roam`, `upcoming_path_requires_climbing`) :
  c'est la partie qui a une ligne de Java par branche et qui se teste sans monde.
- **Le fichier `data/minecolonies/horizon/entity_type/cavalry_horse.json`** : le type
  est `MobCategory.CREATURE` avec `sized(0.70F, 1.6F)`
  (`EntityInitializer.java:147-151`). C'est du contenu, il appartient à
  l'orchestrateur ; `RAPPORT.md` §5 donne les quatre valeurs exactes.
- **Le rendu** (`CavalryOverlayLayer`, 59 lignes ; `CavalryHorseRenderer`) : la seule
  chose que la classe y met est la jauge de préparation (`:48-53`), et le port la
  **calcule** ([`super::spec::readiness_segments`]) sans la dessiner.
