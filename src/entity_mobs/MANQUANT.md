# Ce qui manque au lot raids (`src/entity_mobs/`), et à qui

Un fichier pour les tranches qui écrivent dans ce dossier. Chaque section nomme
la tranche qui l'a écrit, la primitive exacte qui fermerait le trou, et où le
manque coûte. **Rien ici n'est une intention** : ce qui n'est pas exprimable est
mesuré (chemin, ligne), le reste est du contenu à écrire par l'orchestrateur.

| Section | Tranche | Manques |
|---|---|---|
| §1-6 | **T2** (types + équipement) | M-8a, M-8b, deux `a verifier` |
| §7 | **T3** (faire apparaître un raider) | M-1, M-2 (rappel), M-9, M-10, M-11, M-12 |
| §8 | **T4** (vie, dégâts, mort, désenregistrement) | M-8a (rappel), M-13, M-14, M-15, M-16, M-17, M-18 |
| §12 | **T-e2e** (un raider de bout en bout) | M-19, M-20 (rappel M-9/M-11), trois corrections de fait |

---

# T2 — ce qui manque, et à qui

Tranche T2 du lot raids (`GAP_RAIDS.md` §3) : les 36 types de raider et leur équipement.
Livré : `types.rs` (table des 36), `equipment.rs` (l'équipement), 40 tests.

**Aucune primitive du SDK ne manque à T2.** Les deux manques sont du **contenu** (des fichiers
`data/`, que l'orchestrateur écrit) et un troisième point est un **`a verifier`** sur la sémantique
d'un template. Ce fichier donne, pour chaque manque, le contenu exact à écrire — pas une intention.

---

## 1. Les primitives du SDK dont T2 dépend — toutes présentes

Rien à demander au SDK pour cette tranche. Mesuré, pas supposé :

| Besoin | Primitive | Où |
|---|---|---|
| porter un identifiant `minecolonies:barbarian` | `Identifier::from_parts(ns, path)`, `Identifier::parse` | `.horizon/sdk/api/crates/horizon-core/src/identifier.rs:33-75` |
| nommer un emplacement d'équipement | `EquipmentSlot { MainHand, OffHand, Feet, Legs, Chest, Head, Body, Saddle }` | `.horizon/sdk/api/crates/horizon-core/src/equipment_slot.rs:3-12` |
| écrire un item dans un emplacement | `UnspawnedMobEdits::set_equipment(mob, slot, Option<ItemStack>)`, donc `LivingRef`/`EntityRef` au spawn | `horizon-mod-vocab/src/entity/unspawned_mob.rs:56-61`, `host/living.rs:533` |
| résoudre un id d'item en clé du jeu | `Host::item_key(&Identifier) -> Option<ItemKey>` | `horizon-mod-vocab/src/host/items.rs:22` |
| construire la pile | `ItemStack::of(ItemKey)` | `horizon-mod-vocab/src/item/item_stack.rs:165-172` |
| infliger des dégâts typés | `entity_hurt(entity, damage_type: &str, amount, direct, causing)` | `horizon-mod-vocab/src/host/entities.rs:609-619` |

Les deux dernières lignes sont pour T3/T5 ; T2 ne les appelle pas : il ne rend que des données.
**T2 n'importe ni `Host`, ni `LevelRef`, ni un hook** — c'est un module de table, comme T1 est un
module d'arithmétique.

---

## 2. M-8a — les `damage_type` des raiders (33 fichiers `data/`)

### 2.1 Ce que Java déclare, mesuré

`core/generation/defaults/DefaultDamageTypeProvider.java` construit **47** `Map.entry`
(`grep -c 'Map.entry'` = 47) : 4 génériques (`console`, `default`, `despawn`, `nether`), 7 de garde
et de mécanique (`guard`, `guardpvp`, `slap`, `stuckdamage`, `training`, `wakeywakey`, `pierce`),
puis **21** dans le bloc « raids » (`:45-65`) et **15** dans le bloc « camps » (`:67-85`).

Les 21 du bloc raids ne sont pas 21 raiders : trois d'entre eux ne sont pas des types de raider
(`MERCENARY`, `SPEAR`, `VISITOR`). Il reste **18** types de raid + **15** de camp = **33**, ce que
`GAP_RAIDS.md:420-423` annonce. ✔

### 2.2 Le trou que `GAP_RAIDS.md` ne nomme pas : **3 des 36 n'ont pas de `damage_type`**

Il y a **18** camps (`EntityInitializer.java:255-361`) et **15** entrées de camp dans le
provider. Les trois absents sont, nommément :

| Type | Enregistré | `damage_type` |
|---|---|---|
| `minecolonies:campdrownedpirate` | `EntityInitializer.java:345-349` | **aucun** |
| `minecolonies:campdrownedarcherpirate` | `:351-355` | **aucun** |
| `minecolonies:campdrownedchiefpirate` | `:357-361` | **aucun** |

Preuve : `grep -rn 'CAMP_DROWNED' minecolonies-src/src/main/java/` rend l'entité, son œuf
d'apparition et son renderer, **jamais** une constante `DamageSourceKeys` ; et
`DamageSourceKeys.java` n'a que 15 `CAMP_*`, aucun noyé.

Conséquence en Java : `RaiderMeleeAI.java:45` construit la clé depuis le nom
(`minecolonies:campdrownedpirate`) et `Level.damageSources().source(key)` appelle
`getHolderOrThrow`, qui **lève une exception** sur une clé non enregistrée. Les camps noyés de Java
ont donc un défaut réel, pas un défaut du port. Le port ne l'imite pas : `Kind::damage_type()`
répond `None` pour ces trois lignes, et l'appelant doit choisir explicitement quoi faire.

**Décision demandée à l'orchestrateur** (une seule, elle vaut pour les trois) : écrire les trois
fichiers `data/minecolonies/damage_type/campdrownedpirate.json` (etc.), ou réutiliser
`minecolonies:drownedpirate` pour les trois. Le port n'a pas d'avis motivé : Java n'en a pas.

### 2.3 Les 33 fichiers, au format vanilla

Java écrit `new DamageType(msgId, DamageScaling.NEVER, 0.1F)` (`:98`), et `entityDamage` prend
`entityType.getDescriptionId()` — donc `entity.minecolonies.<path>` pour un raider. Le fichier
vanilla 1.20.1 correspondant est, pour **chacun** des 33 :

```json
{
  "message_id": "entity.minecolonies/<path>",
  "scaling": "never",
  "exhaustion": 0.1
}
```

> **Corrigé le 18/11/2026 (tranche e2e, §12.4)** : le `message_id` porte des **points**, pas une
> barre oblique — `entity.minecolonies.barbarian`. `EntityType.getDescriptionId()` rend
> `"entity." + namespace + "." + path`, et `DefaultDamageTypeProvider.java:89-93` passe cette clé
> telle quelle à `new DamageType(...)` (`:98`). Les 33 fichiers écrits depuis portent bien des
> points, et `e2e.rs` le vérifie sur `barbarian`.

avec `<path>` prenant les 33 valeurs `path` de `types.rs` (`barbarian`, `archerbarbarian`,
`chiefbarbarian`, `amazon`, `amazonspearman`, `amazonchief`, `mummy`, `archermummy`, `pharao`,
`pirate`, `archerpirate`, `chiefpirate`, `shieldmaiden`, `norsemenarcher`, `norsemenchief`,
`drownedpirate`, `drownedarcherpirate`, `drownedchiefpirate`, puis les 15 `camp*` correspondants).

Le dossier **n'existe pas encore** et c'est normal : `data/minecolonies/` porte déjà des registres
vanilla (`loot_table/`, `recipe/`, `structure/`, `tags/`) et le dossier `horizon/` porte le contenu
propre à Horizon. Un `damage_type/` rejoint la première famille. `a verifier` : que le chargeur de
Horizon lise les registres vanilla du dossier `data/` d'un mod — c'est le même mécanisme que
`data/minecolonies/loot_table/`, donc c'est très probablement vrai, mais je ne l'ai pas mesuré.

Sans ces fichiers, `entity_hurt` répond `None` (« an unregistered damage type »,
`host/entities.rs:609`) et **la mêlée** ne blesse plus personne. Vingt des trente-six types frappent
au corps à corps — 10 `Melee`, 8 chefs non archers, 2 lanciers — dont **18** ont un type déclaré
et **2** sont le trou de §2.2 (`campdrownedpirate`, `campdrownedchiefpirate`). Les archers, eux, ne sont pas bloqués : `RaiderRangedAI.java:106-123`
tire une `AbstractArrow` dont le `damage_type` est **vanilla** (`minecraft:arrow`). C'est le seul
manque de contenu qui bloque T5 ; il le bloque à moitié.

---

## 3. M-8b — deux items d'équipement absents (`data/`)

`grep -rn 'chiefSword\|pharaoscepter' ModItemsInitializer.java` donne les deux enregistrements
`minecolonies:chiefsword` (`:256`) et `minecolonies:pharaoscepter` (`:262`). **Ni l'un ni l'autre
n'a de fichier** dans `data/minecolonies/horizon/item/` (112 fichiers, aucun des deux).

Les deux classes Java donnent le contenu exact, sans rien inventer :

| Item | Classe Java | Équivalent vanilla | Fichier à écrire |
|---|---|---|---|
| `minecolonies:chiefsword` | `ItemChiefSword extends SwordItem(Tiers.DIAMOND, 3, -2.4f)` (`core/items/ItemChiefSword.java:33`) | les paramètres **sont** ceux de `minecraft:diamond_sword` | `{"template": "minecraft:diamond_sword"}` |
| `minecolonies:pharaoscepter` | `ItemPharaoScepter extends BowItem` avec `.durability(384)` (`core/items/ItemPharaoScepter.java:27-36`) | un **arc** de 384 points de durée, malgré son nom | `{"template": "minecraft:bow", "components": {"minecraft:max_damage": 384}}` |

Deux détails que le nom cache, et qui comptent pour T5 :

- le **sceptre du pharaon est un arc** (`BowItem`). Le pharaon est donc bien un archer qui tire,
  ce qui est cohérent avec `IPharaoEntity extends IChiefMobEntity, IArcherMummyEntity` : son
  « sceptre » n'est pas une arme de mêlée ;
- l'épée de chef est une **épée en diamant**, et elle porte en plus un effet côté joueur (lueur sur
  les barbares proches, lévitation sur les barbares frappés, `ItemChiefSword.java:37-56`) — hors
  T2, ces deux effets ne sont pas portés et n'ont pas à l'être ici.

**La divergence que `GAP_RAIDS.md:428-429` annonce n'existe pas.** Java enregistre l'épée de pirate
sous **`iron_scimitar`** (`ModItemsInitializer.java:260`), exactement le nom du fichier du port
(`data/minecolonies/horizon/item/iron_scimitar.json`). Il n'y a rien à trancher.

Les huit pièces de pirate existent déjà et portent les noms registrés par Java : `pirate_hat`,
`pirate_top`, `pirate_leggins`, `pirate_boots` (set 1, `:282-285`) et `pirate_cap`, `pirate_chest`,
`pirate_legs`, `pirate_shoes` (set 2, `:287-290`). `equipment.rs` les cite par ces noms et un test
les lit à la compilation.

---

## 4. Les 36 `entity_type` JSON — la liste, avec le template de T2

Aucun des 36 types n'a de fichier : `ls data/minecolonies/horizon/entity_type/` ne rend que
`citizen.json`, alors que `data/minecolonies/tags/entity_types/raiders.json` promet déjà les 18
identifiants de raid. C'est le décalage que `GAP_RAIDS.md:66-69` a mesuré ; T2 fournit la colonne
`template` qui manquait, et la forme est celle du citoyen :

```json
{ "template": "minecraft:zombie" }
```

18 fichiers de raid : `barbarian` (zombie), `archerbarbarian` (skeleton), `chiefbarbarian` (zombie),
`amazon` (**skeleton** — c'est l'archer), `amazonspearman` (skeleton), `amazonchief` (**skeleton** —
il est archer), `mummy` (**zombie**, mais il ne porte rien : voir `equipment.rs`),
`archermummy` (skeleton), `pharao` (**skeleton**), `pirate` (zombie), `archerpirate` (**skeleton**),
`chiefpirate` (zombie), `shieldmaiden` (zombie), `norsemenarcher` (skeleton), `norsemenchief`
(zombie), `drownedpirate` (drowned), `drownedarcherpirate` (drowned), `drownedchiefpirate` (drowned).

18 fichiers de camp : les mêmes paths préfixés `camp`, et le même template que leur jumeau
(`types.rs` le porte par ligne, et un test vérifie qu'aucune ligne ne dérive de la décision).

**Ne recopie pas 36 lignes d'attributs.** Les 36 reçoivent la même ligne par défaut
(`core/MineColonies.java:222-258`, 36 `event.put(...)` mesurés) et les différences viennent
d'`initStatsFor` au spawn, qui est T1 + T3.

---

## 5. Ce qui reste `a verifier` pour l'orchestrateur

1. ~~**Un template copie-t-il la *classe* vanilla, ou seulement sa forme ?**~~ **TRANCHÉ — oui, la
   classe.** Mesuré sur le clone du jeu : `class_id()` rend l'id vanilla du template
   (`crates/horizon-client/src/mobs/species.rs:7-16`), la sauvegarde et le réseau le suivent
   (`entity_nbt.rs:813`, `game/network/lan/mod.rs:332`), et les buts comme le feu viennent de
   l'espèce (`mobs/undead.rs:42`, `mobs/ai.rs:2586` + `species.rs:1557-1568`). Un raider
   `minecraft:zombie` **brûle au soleil** — comme un `skeleton` et comme un `drowned`, les trois
   étant dans la balise `#minecraft:burn_in_daylight` : ce n'est donc pas un critère de choix entre
   les templates, seulement une dette commune (`Java` ne le fait pas :
   `api/entity/mobs/AbstractEntityMinecoloniesMonster.java:46` n'est pas un `Monster` vanilla).
   **Les deux substituts proposés ici sont faux** : `minecraft:vindicator` et
   `minecraft:pillager` ne sont **pas** dans `ENTITY_TEMPLATES`
   (`crates/horizon-mod-package/src/content.rs:728-736`), et aucun des 7 légaux n'est un hostile
   qui ne brûle pas. Dossier complet : `RAPPORT_TEMPLATES.md`.
2. **Voir §2.3** : le dossier `data/minecolonies/damage_type/` est-il lu par le chargeur ?
3. **`skeleton` et `drowned` sont-ils admissibles en amont ?** C'est la seule façon d'avoir un
   archer qui tire : le moteur n'a qu'un pipeline de tir de mob, gardé sur la famille `Skeleton`
   (`mobs/undead.rs:148-189` et `:934-984`), et une API de but ne peut pas en fabriquer un
   (`GoalContext::host()` est en lecture seule, `entity/goals.rs:230-233`). Coût mesuré : deux
   tableaux (`content.rs:728-736`, `:745-751`) + la doc `content-mods.md:552-570` + un test.
   Chiffrage des trois options : `RAPPORT_TEMPLATES.md` §4.

---

## 6. Ce qu'il ne faut PAS chercher (non-manques, mesurés)

- **`RaiderType` n'est pas une donnée absente** : c'est l'enum à 5 valeurs de
  `api/entity/mobs/RaiderType.java:7-14`, portée en `types::Family`.
- **aucun `damage_type` de camp noyé n'est « oublié » par le port** : c'est Java qui ne le déclare
  pas (§2.2), et le port l'écrit `None` au lieu d'inventer un id.
- **les sons et les textures** (`AbstractEntityMinecoloniesMonster.java:207-224`, `RaiderSounds`,
  `getTextureId`) sont de la **présentation**, refusée par doctrine (poste 11) ;
  `Stock::texture_roll` ne garde que le **tirage** (3, 4 ou aucun), pas les fichiers.
- **les marqueurs de couleur** ne manquent pas non plus : `crate::compatibility::markers`
  (`RaiderColor`, `Subject::Raider`) porte déjà les six couleurs, et
  `types::Kind::walks_toward_colony` est le prédicat `instanceof AbstractEntityMinecoloniesRaider`
  qu'elles utilisent (`JourneymapPlugin.java:147`). Les recopier ici aurait fait une deuxième copie.
- **`setCanBeStuck`** (T7) n'a pas d'équivalent et n'en a pas besoin : il ne protège que le
  navigateur du moteur, que le port ne possède pas.

---

# T3 — ce qui manque pour faire apparaître un raider

Tranche T3 : `spawn.rs` (la spirale, les attributs, l'équipement, l'enregistrement) et
`state.rs` (l'attachement qui remplace `TAG_TIME`/`TAG_COLONY_ID`/`TAG_EVENT_ID`).
**Six manques, dont deux déjà nommés par `GAP_RAIDS.md` §4.1** — et un septième point qui
n'est *pas* un manque du SDK mais du faux hôte des tests, nommé ici pour qu'il ne se
confonde pas avec les autres.

## 7.0 Ce que T3 n'a **pas** eu besoin de demander

Mesuré, pas supposé. Chaque ligne a été vérifiée contre `surface.json` du SDK :

| Besoin Java | Primitive utilisée | Où |
|---|---|---|
| `entityToSpawn.create(world)` + `addEntity` (`RaiderMobUtils.java:123-134`) | `LevelRef::spawn_mob(host, kind, pos, reason) -> Option<EntityRef>` | `host/levels.rs:795-810` |
| `setColony`/`setEventID` (`Raider:135-136`) et les trois tags (`:227-229`) | `AttachmentType` + `AttachmentCodec` | `runtime/attachments.rs:355-372` |
| écrire l'attachement | `host.attachments() -> &mut dyn AttachmentStore` puis `RAIDER.set(store, Holder::Entity(id), value)` | `ModStateHost::attachments`, `handle:AttachmentType::set` |
| `setMobAttributes` → `setBaseValue` (`RaiderMobUtils.java:71-72`, `Monster:245-250`) | `LivingRef::set_attribute_base(&mut host, id, base) -> bool` | `handle:LivingRef::set_attribute_base` |
| `setHealth(getMaxHealth())` (`Monster:251`) | `LivingRef::set_health(&mut host, f32) -> bool` | `handle:LivingRef::set_health` |
| `getEntitiesOfClass`-free : retrouver le vivant d'une entité | `Host::living(EntityRef) -> Option<LivingRef>` | `handle:LivingRef`, `prelude::LivingHost::living` |
| `setEquipment` (`RaiderMobUtils.java:155-202`) | `LivingRef::set_equipment(&mut host, slot, Option<ItemStack>)` et `UnspawnedMobEdits::set_equipment` | `handle:LivingRef::set_equipment`, `entity/unspawned_mob.rs:56-61` |
| `new ItemStack(item)` | `Host::item_key(&Identifier) -> Option<ItemKey>` + `ItemStack::of(ItemKey)` | `host/items.rs:22`, `item/item_stack.rs:165` |
| `entity.remove(RemovalReason.DISCARDED)` (`EventManager.java:109`) | `EntityRef::discard(&mut host) -> bool` | `handle:EntityRef::discard` |
| `colony.getEventManager().registerEntity` (`Raider:411`) | `EventBook::register_entity(id) -> Route` | `src/manager_05/events.rs:363` |

**Deux choses que T3 s'interdisait d'inventer et n'a pas inventées.** L'orientation
aléatoire de `:133` (`Mth.wrapDegrees(random.nextDouble() * 360)`) n'est pas redessinée :
`spawn_mob` tire déjà un lacet aléatoire du flux du niveau pour le mob qu'il fabrique
(« with a random yaw from the level random », `host/levels.rs:795-810`). Et le **coin du
capitaine pirate** (`new Random().nextBoolean()`, `RaiderMobUtils.java:186`) tire du flux du
niveau via `LevelRef::with_random` (`world/types.rs:347-357`), parce que c'est la seule
source que le port possède ; Java sème un `Random` neuf, donc le flux du niveau n'est **pas**
ce que Java consomme — la distribution est la même, la suite ne l'est pas, et c'est écrit
dans `spawn.rs` §6.

## M-1 / M-2 — rappel : une colonie par identifiant, et un record par position

Déjà nommés en `GAP_RAIDS.md` §4.1 ; T3 est la première tranche qui **paie** leur absence.

| | Signature qui fermerait le trou | Ce que T3 fait en attendant |
|---|---|---|
| **M-1** | `pub fn colony_by_id(host: &dyn Host, level: LevelRef, id: i32) -> Option<(Colony, [i32; 3])>` dans `src/wiring.rs` | l'attachement sauve `main_pos` (`state::KEY_MAIN_POS`) et `state::Raider::reload` rend `Reload::Keep(main_pos)` — la position, pas la colonie |
| **M-2** | rendre `src/wiring.rs:249 record_at` → `pub(crate)` | rien dupliqué : `spawn.rs` et `state.rs` **ne lisent aucun compound de colonie**. Le `Keep` nomme la position, et c'est l'appelant qui appellera `record_at` le jour où il sera public |

**Conséquence mesurée, à ne pas lisser.** `Raider:253` résout la colonie par son id ; le port
ne peut pas, donc `Raider::reload` ne rend `Discard(NoColony)` que pour l'id **0**. Un raider
dont l'id ne correspond à aucune colonie est *gardé* par le port et *retiré* par Java — c'est
la moitié honnête de la règle, pas la règle entière, et `state.rs` le dit à l'endroit exact.

## M-9 — l'attribut `minecolonies:mc_mob_damage` n'est déclaré nulle part

**Mesure.** `rg 'mc_mob_damage'` sur tout le dépôt hors `src/entity_mobs/` ne rend **rien** :
`data/minecolonies/horizon/` ne contient que `block/`, `creative_tab/`, `entity_type/`,
`item/`, et aucune déclaration d'attribut n'existe dans `src/lib.rs`. Or
`spawn.rs::attributes` écrit cet attribut sur **chaque** raider
(`RaiderMobUtils.java:45`, `Monster:245`) : sans déclaration, `living_set_attribute_base`
répond `false` et `spawn_raiders` rend `Refusal::Attribute("minecolonies:mc_mob_damage")`
après avoir retiré le raider. Autrement dit : **aucun raider ne peut apparaître tant que
M-9 est ouvert**, et c'est la seule chose qui bloque T3 de bout en bout.

**La primitive existe** (donc ce n'est pas un manque du SDK, c'est une déclaration à écrire) :

```
fn declare_attribute(
    &mut self,
    path: &str,          // "mc_mob_damage" → minecolonies:mc_mob_damage
    default: f64,        // 2.0   (RaiderMobUtils.java:45)
    min: f64,            // 1.0   (:45)
    max: f64,            // 20.0  (:45)
    sync: bool,          // Attribute.setSyncable — Java ne l'appelle pas sur ce
                         // RangedAttribute ; la valeur vanilla 1.20.1 est `true`,
                         // `a verifier` sur la 26.3 d'Horizon
    sentiment: Sentiment,        // Attribute.setSentiment, POSITIVE par défaut
    tooltip: AttributeTooltip,   // PercentageAttribute / BooleanAttribute / base id
) -> Result<(), AttributeRegistrationError>
```
(`method:AttributesRegistrar::declare_attribute`, `surface.json:50554-50557`.)

**Où l'écrire.** L'orchestrateur seul : c'est une déclaration à l'enregistrement, donc
`src/lib.rs` (avec `Registrar`/`AttributesRegistrar`), pas `src/entity_mobs/`. La clé de
traduction du tooltip est `attribute.name.minecolonies.mc_mob_damage`
(`surface.json:50555`) et n'a pas besoin d'exister pour que l'attribut fonctionne.

## M-10 — `SOLID_AIR_POS_SELECTOR` : aucune lecture de solidité/air d'un bloc

**Ce que Java fait.** La position d'apparition n'est pas le point de déviation : c'est le
résultat d'une recherche 5×5 autour de lui,
`BlockPosUtil.findAround(world, spawnLocation.offset(dx, 0, dz), 5, 5, SOLID_AIR_POS_SELECTOR)`
(`RaiderMobUtils.java:127`), où le sélecteur est
« le bloc est **solide ou liquide** et les **deux blocs au-dessus sont de l'air** »
(`api/util/BlockPosUtil.java:63-66`). Avec un repli `spawnLocation.above()` quand rien ne
convient (`:128-131`).

**Ce que le SDK offre.** `LevelRef::block_state(pos) -> Option<BlockState>`
(`host/levels.rs:298-304`) — mais `BlockState` n'a **que** `block`, `property`, `ordinal`,
`with` (`handle:BlockState::*`, quatre entrées). Pas de `isSolid`, pas de `isAir`, pas de
`liquid`. Un `BlockKey` ne dit rien de la forme d'un bloc. Donc le sélecteur n'est **pas
exprimable**, et le port n'a pas de repli honnête à mettre à la place.

**Ce que T3 fait.** Il apparie à `at + (dx, 0, dz)` — c'est exactement ce que la recherche
répond quand ce bloc est du sol ordinaire, le cas pour lequel un raid est construit — et il
ne prend **pas** le repli `above()` : le prendre sans la recherche mettrait *tous* les
raiders un bloc trop haut. Conséquence mesurée : sur une falaise ou dans l'eau, un raider
peut apparaître dans un bloc, ce que la recherche de Java empêche.

**Signature qui fermerait le trou** (au choix, la seconde est plus utile) :

```
impl BlockState {
    fn flags(&self, host: &dyn Host) -> Option<BlockFlags>;  // solid, liquid, air
}
pub struct BlockFlags { pub solid: bool, pub liquid: bool, pub air: bool }
```
ou, côté `levels` :
```
fn level_block_flags(&self, level: LevelRef, pos: [i32;3]) -> Option<BlockFlags>;
```
Avec elle, `findAround` est une traduction littérale de `:1035-1080` et rien d'autre ne
change dans `spawn.rs` : `spawn_position` reçoit le résultat de la recherche au lieu de
`at + (dx, 0, dz)`.

## M-11 — le faux hôte des tests ne sait ni attacher, ni statuer, ni retirer

**Ce n'est pas un manque du SDK** : c'est `src/harness/host.rs`, que T3 n'a pas le droit
d'écrire (dossier d'un autre agent). Trois des quatre tests demandés par le brief ne peuvent
pas tourner tant que ce fichier n'implémente pas :

| Ce qui manque dans `FakeHost` | Pourquoi T3 en a besoin | Ce que le test ne peut pas faire |
|---|---|---|
| `ModStateHost::attachments` | `spawn.rs::adopt` écrit l'attachement | vérifier les 5 champs **dans le faux** (le codec, lui, est testé) |
| `LivingHost::living` + `LivingBackendMut::{living_set_attribute_base, living_set_health, living_set_equipment}` | les attributs et l'équipement de `adopt` | observer l'ordre et les valeurs des écritures |
| `EntitiesBackendMut::entity_discard` **et** un `Call::Discard` dans `src/harness/calls.rs` | `adopt` retire un raider que l'événement refuse (`Route::Discarded`, `EventManager.java:109`) | le test « un raider sans événement est retiré (`Call::Discard` observé) » du brief : **`Call::Discard` n'existe pas** dans l'énumération, et l'appel paniquerait (`entity_discard` n'est pas dans la liste `except(...)`) |
| `ItemsHost::item_key` | le capitaine pirate résout ses 5 items | rien de T3 ne l'exige pour les 34 autres types (`coin_matters` est faux) |
| `EntitiesBackendMut::entity_set_rotation` | **inutile** : le lacet vient de `spawn_mob` | — |
| `LevelRandomHost::random` / `level_set_random` | le coin du capitaine | — |

**Ce que T3 a livré à la place, et qui tourne aujourd'hui** : la spirale (`deviations`,
`spawn_positions`, `next_deviation`), les cinq écritures d'attributs et leur ordre
(`attributes`), les refus nommés **sans un seul appel au host** (`NoLevel`, `ZeroCount`,
`NoColony`, `NoEvent`, `NotARaidKind`, `NotFinite`), un `SpawnRefused` réellement observé
sur les `Call::Spawn` du faux, et l'aller-retour du codec. Les quatre tests du brief sont
couverts **par la décision** ; l'observation du retrait et des écritures attend M-11.

## M-12 — le hook `finalize_spawn` a un hôte en lecture seule, donc pas de tirage

**Mesuré.** La signature du hook est
`fn finalize_spawn(&self, _: &dyn Host, _: &mut FinalizeSpawnEvent<'_>) -> Flow`
(`surface.json:58649`). `LevelRef::with_random` exige `&mut dyn ServerHost`
(`world/types.rs:347-357`) ; un `&dyn Host` ne le donne pas.

**Ce que ça coûte, exactement.** Un capitaine pirate **fabriqué par le jeu** (apparition
naturelle, `/summon`) reçoit le cimeterre (`RaiderMobUtils.java:183`) et le **second** jeu de
quatre pièces (`:193-199`, `FALLBACK_PIRATE_ARMOUR = false`) au lieu d'un tirage. Sur le
chemin d'un raid, l'erreur ne dure pas : `spawn_raiders` réécrit avec un vrai tirage, et
l'ordre de Java est le même (`:167` puis `:376` — le second gagne).

**Signature qui fermerait le trou** : `fn finalize_spawn(&mut self, _: &mut dyn ServerHost,
…)`, ou à défaut une graine fournie par l'événement. Tant que le hook est en lecture seule,
`FALLBACK_PIRATE_ARMOUR` reste, et un test ne peut pas distinguer les deux jeux.

## 7.1 Deux prémisses du brief que T3 corrige

1. **« L'application des attributs au spawn passe par le hook `finalize_spawn` »** — faux.
   `Raider:367-378` n'appelle que `RaiderMobUtils.setEquipment(this)` ; les attributs
   arrivent dans `registerWithColony` (`:410`), sur un mob **déjà dans le monde**, parce
   qu'ils dépendent du niveau de raid et de la difficulté de la colonie. T3 garde la
   séparation : `spawn.rs::finalize` équipe, `spawn.rs::adopt` écrit les attributs.
2. **« `spawn_raiders(host, level, kind, count, at, colony, event_id)` »** — le paramètre
   `colony` n'a pas d'objet à recevoir : `crate::colony::Colony`
   (`src/colony/colonie.rs:211-228`) ne porte **pas** de `IRaiderManager`. Les quatre
   lectures de Java (`getID`, `getRaidDifficultyModifier`, `getColonyRaidLevel`,
   `getEventManager`) sont donc composées par l'appelant dans `spawn::RaidTarget`. Ce n'est
   pas un contournement : c'est la forme du port, et elle est écrite dans la doc du type.

---

# T4 — ce qui manque à la vie, aux dégâts et à la mort d'un raider

Tranche T4 : `life.rs` (le tick, l'invulnérabilité, les collisions, la cadence,
l'enregistrement, le despawn, la mort) et `damage.rs` (le plancher d'environnement, le
coup de joueur, les épines, monstre contre monstre, la mise à l'échelle).
**40 tests**, aucun n'appelle le host : tout ce qui décide est pur, et ce qui touche le
monde est nommé ici.

## 8.0 Ce que T4 n'a **pas** eu besoin de demander

| Besoin Java | Primitive utilisée | Où |
|---|---|---|
| `level().getGameTime()` (`Raider:221`, `:304`) | `LevelRef::game_time(&dyn Host) -> Option<i64>` | `host/levels.rs:398` |
| `level().isAreaLoaded(pos, 3)` (`:204`) | `LevelRef::is_loaded(&dyn Host, pos) -> bool`, appelé aux quatre coins | `host/levels.rs:347` |
| `changeDimension → null` (`Monster:229-234`, `Raider:236-241`) | hook `entity_travel_to_dimension` (`Flow::Cancel`) | `hooks/entity_travel_to_dimension.rs:4-12` |
| `MobEffects.MOVEMENT_SPEED` + `MobEffectInstance` (`:339`) | `KeysHost::effect_key` + `ActiveEffect::new` | `host/keys.rs:28`, `entity/types.rs:274-300` |
| `entity.getBoundingBox().expandTowards(7,3,7)` (`RaiderMobUtils:214-217`) | `EntityRef::bounding_box(&dyn Host) -> Option<[[f64;3];2]>` | `handle:EntityRef::bounding_box` |
| `getEntitiesOfClass(AABB.ofSize(pos,20,5,20))` (`Monster:299`) | `LevelRef::entities_in(&dyn Host, min, max)` | `host/levels.rs:282-288` |
| `threatTable.getThreatFor` / `addThreat` (`Monster:297-304`) | `ThreatTable::threat_of` / `add_threat` (déjà porté) | `src/entity_ai/threat.rs:457`, `:426` |
| le plancher d'environnement (`:486-490`) et la mise à l'échelle (`:469-473`) | `stats::env_damage_refused`, `stats::scaled_damage` (T1) | `src/entity_mobs/stats.rs:604`, `:639` |
| `registerEntity` / `unregisterEntity` / `onEntityDeath` (`:411`, `:385`, `:421`) | `EventBook::{register_entity, unregister_entity, entity_died}` | `src/manager_05/events.rs:363`, `:372`, `:377` |
| `setPassThroughRaid` (`Raider:363`) | `manager_03::raid::Manager::set_pass_through` | `src/manager_03/raid.rs:863-867` |

## M-13 — le hook `mob_despawn` ne peut pas répondre `removeWhenFarAway`

**Ce que le brief demande.** « despawn → `mob_despawn` : `Allow` quand `now - spawn_time
>= 36000` ou quand la colonie est absente et la zone chargée (`Raider:202-205`,
`:219-222`) ».

**Trois mesures qui l'empêchent, et une qui le déconseille.**

1. **Le hook ne donne ni horloge ni niveau.** Son payload est
   `MobDespawnEvent { dimension: &str, mob: MobRef, kind: &str, pos: [f64;3], result: &mut
   Despawn }` (`generated/mod_api_generated.rs:15965`), et son hôte est `host = "read"`,
   donc `&dyn Host` — le doc du hook dit explicitement « given as data because a mob taken
   out for its tick does not resolve through its handle yet »
   (`hooks/mob_despawn.rs:7`). Or `Raider:221` a besoin de
   `level().getGameTime()`, et `:204` de `level().isAreaLoaded(...)` : les deux
   demandent un `LevelRef`, que le payload ne porte pas et que `&dyn Host` ne donne pas
   (`Host` n'inclut pas `ServicesHost`, donc pas `host.levels()`). Le kind de
   `event.kind` dit seulement *si* c'est un raider, pas depuis quand.
2. **L'attachement est illisible par le chemin normal.** `ModStateHost::attachments`
   prend `&mut self` (`host/mod_state.rs:18`) ; un hôte en lecture ne l'a pas. La seule
   lecture possible est `attachment_query` (`:12-14`, `&self`) puis
   `AttachmentQuery::get` — donc `time`/`colony` seraient atteignables, mais pas `now`.
3. **`Allow` perd la notification de mort.** Java ne « despawn » pas un raider par le
   moteur : il appelle `die(damageSources().source(DESPAWN))` **puis**
   `remove(DISCARDED)` (`Raider:316-321`), et `die` est ce qui prévient la colonie
   (`:415-423`). Un `Despawn::Allow` jette l'entité sans passer par `die` : le raid ne
   verrait jamais son raider mourir et son compte ne descendrait pas.
4. **Et de toute façon la règle est morte côté vanilla** — voir §8.1 : les deux
   constructeurs posent `setPersistenceRequired()`, donc `checkDespawn` n'appelle jamais
   `removeWhenFarAway`. Le port garde la règle (`Life::remove_when_far_away`, testée)
   et l'appelle depuis le tick, là où Java l'atteint vraiment.

**Signature qui fermerait le trou**, si l'orchestrateur veut un jour un vrai hook :

```
pub struct MobDespawnEvent<'a> { …, pub level: LevelRef, pub now: i64 }
```
et, pour ne pas perdre la mort, `Despawn::Kill { damage_type: &'static str }` à la place
de `Allow` — le moteur appellerait `EntityRef::hurt` puis `remove`.

## M-14 — la ré-inscription du tick ne peut pas refaire `setMobAttributes`

`registerWithColony` (`:403-413`) fait `RaiderMobUtils.setMobAttributes(this,
getColony())` (`:410`) : il lui faut `getRaidDifficultyModifier()` et
`getColonyRaidLevel()`, donc **la colonie**, donc M-1. Le port écrit le livre
(`EventBook::register_entity`) et rend `Tick::registered == true` ; l'appelant écrit les
attributs s'il a la colonie en main.

**Conséquence mesurée.** Un raider rechargé garde les valeurs d'attributs que le moteur a
restaurées de sa propre sauvegarde (vanilla sauve `Attributes`), là où Java les réécrit.
Les deux coïncident tant que le niveau de raid de la colonie n'a pas bougé pendant que le
raider était déchargé ; sinon le raider garde l'ancien. C'est nommé dans `life.rs`, à
`Life::register`.

**Signature qui fermerait le trou** : M-1 (`colony_by_id`), rien de plus.

## M-15 — la « claim map » : à quelle colonie appartient un chunk

`onEnterChunk` lit `ColonyUtils.getOwningColony(chunk)` (`:359`) et marque **l'autre**
colonie (`:363`). Le port n'a pas d'index de claims (`src/wiring.rs:32-37` le déclare
manquant), donc `Life::pass_through_target(owning: Option<i32>)` reçoit l'identifiant et
rend la décision. `set_pass_through(now)` existe déjà (`manager_03/raid.rs:863`).

**Signature qui fermerait le trou** :
`pub fn owning_colony(host: &dyn Host, level: LevelRef, chunk: [i32; 2]) -> Option<i32>`
dans `src/wiring.rs`, appuyée sur un index de claims.

## M-16 — `setCampFireTime(0)` n'a pas d'objet

`Raider:453-457` : quand un raider prend un coup d'une entité vivante, Java remet à zéro le
minuteur du campfire de l'événement, s'il en a un
(`if (event instanceof IColonyCampFireRaidEvent) ((IColonyCampFireRaidEvent)
event).setCampFireTime(0)`). Le port n'a **ni campfire ni phase de préparation** (M-4 de
`GAP_RAIDS.md` §4.1), donc `damage::Outcome::Lands.campfire` est le drapeau de la règle et
personne ne peut encore le consommer.

**Signature** : celle de M-4 (`Raid::campfire(roll)`), plus un
`Raid::clear_campfire_time()` sur l'événement.

## M-17 — la diffusion de menace s'arrête à la décision

`Monster:299-303` énumère `getEntitiesOfClass(AbstractEntityMinecoloniesMonster.class,
AABB.ofSize(position(), 20, 5, 20))` et ajoute `addThreat(attacker, 0)` sur chacun. Tout
est exprimable — `threat_box` donne la boîte, `LevelRef::entities_in` la liste,
`EntityRef::kind` + `types::from_identifier` le filtre — mais `EntityTypeKey::id` fait
`expect("registry key metadata requires a game host")`
(`generated/mod_api_generated_host.rs:1408`) : la fonction paniquerait sur un hôte sans
registre, et le faux hôte des tests n'a pas `entity_kind`. `damage.rs` rend donc
`broadcast: bool` et laisse la marche à l'appelant, qui a le `level`.

**Ce n'est pas un manque du SDK**, c'est un choix d'ordre : la marche de voisinage est du
monde, la décision est une règle, et un test ne peut vérifier que la seconde.

## M-18 — le faux hôte ne sait ni nommer un type d'entité ni résoudre un effet

`src/harness/host.rs` (dossier d'un autre agent) n'implémente ni
`EntitiesHost::entity_kind` / `KeysHost::entity_type_key_id`, ni `KeysHost::effect_key`.
Trois choses de T4 restent donc **écrites mais non testées dans le harnais** :

| Fonction | Ce qu'elle appelle | Ce qu'un test ne peut pas faire |
|---|---|---|
| `life::travel` (le hook `entity_travel_to_dimension`) | `EntityRef::kind` + `EntityTypeKey::id` | vérifier qu'un barbare est retenu et qu'un citoyen passe |
| `life::speed_effect` | `KeysHost::effect_key("minecraft:speed")` | vérifier les 60 ticks et l'amplificateur 1 dans un effet construit |
| `damage` + `life` pour tout ce qui écrit sur le monde | `LivingRef::hurt`, `add_effect`, `EntityRef::set_invulnerable` | observer les écritures (mêmes manques que M-11) |

Ce qui **est** testé sans hôte : les 40 tests des deux fichiers, dont les six du brief et un
test de refus par refus nommé (`monster_attacker`, `temp_immunity`, `env_cooldown`,
`env_floor`, `no_colony`, `no_event`, `dead`, `already_notified`, `already_removed`,
`already_registered`).

## 8.1 Deux défauts de Java mesurés, gardés tels quels (pas des manques)

1. **Les champs masqués.** `AbstractEntityMinecoloniesRaider` déclare son propre
   `invulTime` (`:114`) et son propre `collisionCounter` (`:129`) par-dessus ceux de
   `AbstractEntityMinecoloniesMonster` (`:56`, `:66`). Dans `Monster.push`, le nom résout
   vers le champ de la **base** ; or aucune ligne de `Monster.java` ne décrémente
   `invulTime` (`grep -n invulTime` sur le dossier `api/entity/mobs/` rend quatre lignes :
   les deux déclarations, `Monster:135`, et `Raider:275-277` qui écrit celui du raider).
   Conséquence : **un mob de MineColonies ne pousse jamais une entité**, et tout le
   compteur de collisions de `:140-148` est inatteignable en jeu. Le port garde les deux
   règles (`Pushing::refuses_push` pour la mesure, `Pushing::push` pour l'arithmétique) et
   deux tests disent laquelle est vraie aujourd'hui.
2. **`isRegistered = true` après un refus.** `registerWithColony` écrit `isRegistered =
   true` (`:412`) **quelle que soit** la réponse de `registerEntity`, alors que
   `EventManager.registerEntity` a déjà retiré l'entité (`EventManager.java:107-110`). Un
   raider refusé est donc marqué enregistré **et** mort, et `if (isRegistered)
   super.aiStep()` (`:346-349`) tourne une fois dessus. `life::Life::register` reproduit
   exactement cela, et un test le fige.

---

# T-e2e — ce qui manque pour qu'un raider soit visible **de bout en bout**

Tranche e2e (`src/entity_mobs/e2e.rs`, 18/11/2026) : les tranches T1-T4 ont livré les pièces, aucune
ne prouvait qu'un seul raider tient debout du premier champ de sa ligne Java jusqu'aux objets de sa
table de butin. Deux tests le font maintenant pour `minecolonies:barbarian` et
`minecolonies:archerbarbarian`. **Ce qui suit est mesuré, pas souhaité** : deux manques, trois
corrections de fait, et trois choses qu'il ne faut pas chercher.

## 12.1 Où la marche s'arrête, exactement

Le chemin complet d'un raider de raid, tel que `spawn::spawn_raiders` l'écrit (`spawn.rs:341-408`) :

| # | Étape | État |
|---|---|---|
| 1 | `types::from_path` / `from_identifier` — la ligne de table | vérifié par `e2e.rs` |
| 2 | `spawn::stats_for` + `spawn::attributes` — les cinq attributs | vérifié contre `RaiderConstants.java` |
| 3 | `equipment::equipment_of` — l'arme et son emplacement | vérifié contre `RaiderMobUtils.java:157-201` |
| 4 | **`host.attachments()`** — l'attachement `Raider` (colonie, event, position) | **M-11 : absent du faux hôte** |
| 5 | **`host.living(entity)`** puis `set_attribute_base` ×5 + `set_health` | **M-11 (+ M-9 pour `mc_mob_damage`)** |
| 6 | `target.events.register_entity` | vérifié sans hôte (`EventBook`, `life::Life::register`) |
| 7 | `damage::hurt` — le coup de joueur, la mise à l'échelle, la menace | vérifié contre `Raider:451-475` + `Monster:304` |
| 8 | `life::Life::die` — `onEntityDeath` | vérifié contre `Raider:415-423` |
| 9 | **le tirage de la table de butin** | **M-19 : le faux hôte n'a pas `level_roll_loot`** |
| 10 | les objets eux-mêmes | vérifiés dans `data/`, contre `DefaultEntityLootProvider.java:59-70` |

Aucune étape n'est « inventée » : celles de 4, 5 et 9 s'arrêtent, et le test le dit à l'endroit
exact au lieu de fabriquer un hôte.

## 12.2 M-19 — `LevelsBackendMut::level_roll_loot` manque au faux hôte

**Ce n'est pas un manque du SDK** : la primitive existe, mesurée à
`.horizon/sdk/api/crates/horizon-mod-vocab/src/host/levels.rs:1129-1136` :

```
fn level_roll_loot(&mut self, level: LevelRef, table: &str, origin: [f64; 3],
                   tool: Option<&ItemStack>, entity: Option<EntityRef>)
    -> Result<Option<Vec<ItemStack>>, StackWriteError>
```

`src/harness/host.rs` implémente `LevelsBackendMut` (`:307-349`) avec la seule `level_spawn_mob`.
Conséquence mesurée : `e2e.rs` rejoue **à la main** la boucle du moteur
(`crates/horizon-items/src/items.rs:2291-2305`, poids absent = 1 à `:2200`) sur le JSON réel, au
lieu d'appeler le tirage du jeu. Un test qui rejoue une boucle de 8 lignes n'est pas faux, mais il
ne prouve pas que le moteur lit ce fichier : il prouve que le fichier est celui que le moteur
demande (`random_sequence` + jointure `entities/<path>`).

**Signature qui fermerait le trou**, dans `src/harness/host.rs` (dossier d'un autre agent), avec
les six bandes de `entities/barbarian.json` (0-79 rien, 80 diamant, 81-82 or, 83-87 fer, 88-93
pierre, 94-96 tome) et les trois de `entities/archerbarbarian.json` (0-79 rien, 80-89 arc, 90-94
tome) comme réponses fixes :

```rust
impl LevelsBackendMut for FakeHost {
    fn level_roll_loot(
        &mut self,
        _level: LevelRef,
        table: &str,
        _origin: [f64; 3],
        _tool: Option<&ItemStack>,
        _entity: Option<EntityRef>,
    ) -> Result<Option<Vec<ItemStack>>, StackWriteError>;
}
```

## 12.3 M-20 — `spawn_raiders` reste inobservable de bout en bout (rappel M-9 + M-11)

Ce n'est pas un manque neuf, c'est le **coût** de deux manques déjà nommés, mesuré sur un seul
raider :

- un barbare n'est pas un capitaine pirate (`spawn.rs:433-439`, `coin_matters` faux), donc
  `spawn_raiders` l'appelle dans cet ordre : `level.spawn_mob` (le faux hôte répond, `Call::Spawn`),
  puis **`host.attachments()`** (`spawn.rs:444`) — c'est le **premier** appel qui manque, et le test
  ne peut pas l'observer ;
- puis `host.living(entity)` (`spawn.rs:453`, `:462`) et `set_attribute_base` ×5, dont
  `minecolonies:mc_mob_damage` que **rien ne déclare** (M-9) : même avec un hôte complet,
  `spawn_raiders` rendrait `Refusal::Attribute("minecolonies:mc_mob_damage")` et retirerait le
  raider.

`e2e.rs` part donc de `stats_for` + `attributes` — l'arithmétique exacte de `:458-473` — et le dit.
**Fermer M-9 est une condition nécessaire pour qu'un test d'intégration du spawn existe** ; M-11 en
est la seconde.

## 12.4 Trois corrections de fait, mesurées le 18/11/2026

1. **`message_id` d'un `damage_type` : des points, pas une barre oblique.** Le §2.3 de ce fichier
   donnait `entity.minecolonies/<path>` ; `EntityType.getDescriptionId()` rend
   `entity.minecolonies.barbarian`, et c'est cette clé que `DefaultDamageTypeProvider.java:89-93`
   passe à `new DamageType(...)` (`:98`). Les 33 fichiers du dépôt portent bien des points, et
   `e2e.rs` le vérifie sur `barbarian`. **Le §2.3 est corrigé au-dessus.**
2. **Les manques de contenu de §3, §4 et M-8b sont fermés.** Mesuré :
   `data/minecolonies/damage_type/` = **33** fichiers (18 raid + 15 camp) ;
   `data/minecolonies/horizon/entity_type/` = **37** (les 36 raiders + `citizen.json`) ;
   `chiefsword.json` et `pharaoscepter.json` existent dans `data/minecolonies/horizon/item/`.
   `e2e.rs` lit `entity_type/barbarian.json` (`"template": "minecraft:zombie"`), `damage_type/barbarian.json`
   et `item/ancienttome.json` par `include_str!`, donc une suppression casse la compilation.
3. **Le trou de §2.2 est toujours ouvert, et il est chez Java** : `grep -c camp` sur
   `data/minecolonies/damage_type/` = 15 et les trois `campdrowned*` n'y sont pas. Rien n'a changé
   et rien ne doit être inventé : `Kind::damage_type()` répond `None` pour ces trois lignes.

## 12.5 Ce qu'il ne faut PAS chercher (non-manques, mesurés)

- **Aucun module de butin dans le port, et c'est correct.** Java ne roule pas la table du raider
  lui-même : `LivingEntity.dropAllDeathLoot` le fait, et le moteur Horizon aussi
  (`crates/horizon-client/src/mobs/drops.rs:512-560` puis `:723-735`, qui dérive
  `{namespace}:entities/{path}` du **kind**). Un mod qui la roulerait doublerait le butin. La
  primitive `LevelRef::roll_loot` existe pour un mod qui veut les piles **sans** les jeter (un
  sas, un coffre) ; un raider qui meurt n'en a pas besoin.
- **Le `"template": "minecraft:zombie"` n'empêche pas le butin.** `is_monster` est vrai pour
  `Species::Zombie` (`drops.rs:88`, `:725`), donc la table du kind est roulée ; c'est le **kind**
  (`minecolonies:barbarian`) qui choisit la table, pas l'espèce copiée.
- **`ancienttome` n'est pas un item vanilla manquant** : `data/minecolonies/horizon/item/ancienttome.json`
  (`{"template": "minecraft:paper", "max_stack_size": 64}`) le déclare, et `e2e.rs` le lit.
