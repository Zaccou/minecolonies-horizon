# La décision de template des raiders contre les templates légaux du moteur

**Aucune ligne de code changée, aucun `cargo` lancé.** Le livrable est ce rapport : la réponse
du point 4 est (b), et (b) est possible — donc la condition qui autorisait à toucher au code
n'est pas remplie.

Mesures faites sur : `src/entity_mobs/types.rs` du port, le clone du jeu `arismoko/horizon` monté
en `/workspace/horizon` (branche de travail de l'orchestrateur), le SDK épinglé du port
(`.horizon/sdk/api/crates/`, même `GoalContext` que le clone), et `minecolonies-src/`.

---

## 0. Ce que j'ai trouvé, en une ligne par point

1. **16 types prennent `skeleton`, 6 prennent `drowned`, 14 prennent `zombie`** (§1).
2. `template` **n'est pas seulement validé** : il est consommé quatre fois — admission, ligne de
   `entity-types.json`, espèce du mob, et de là buts/attributs/classe/sauvegarde (§2).
3. Un archer bâti sur `minecraft:zombie` perd **le tir entier** : pas l'arc en objet (le port le
   lui met dans la main) mais **le seul pipeline de tir du moteur**, qui est réservé à la famille
   `Skeleton` en dur. Il garde un arc dans la main et frappe au corps à corps avec (§3).
4. Recommandation : **(b) demander `skeleton` et `drowned` en amont**, parce que le côté jeu les
   supporte déjà entièrement et que (a) détruit le comportement de 22 types sur 36 (§4).

---

## 1. Le décompte, par script sur `KINDS`

Script (relit la table, ne recopie rien) :

```sh
cd /workspace/port-minecolonies && python3 - <<'EOF'
import re
from collections import Counter
src = open('src/entity_mobs/types.rs').read()
start = src.index('pub const KINDS: &[Kind] = &[')
blocks = re.split(r'\n    Kind \{', src[start:src.index('\n];', start)])[1:]
rows = []
for b in blocks:
    g = lambda f: re.search(r'\n        %s: (.*),' % f, b).group(1).strip()
    r = dict(path=g('path').strip('"'), stock=g('stock'), role=g('role'),
             camp=g('camp') == 'true', archer=g('archer') == 'true', template=g('template'))
    r['ranged'] = r['archer'] or r['role'] == 'Role::Spearman'
    rows.append(r)
print(len(rows), Counter(r['template'] for r in rows))
for t in ('TEMPLATE_MELEE', 'TEMPLATE_RANGED', 'TEMPLATE_DROWNED'):
    print(t, sorted(r['path'] for r in rows if r['template'] == t))
EOF
```

Résultat : **36 lignes**, `{TEMPLATE_RANGED: 16, TEMPLATE_MELEE: 14, TEMPLATE_DROWNED: 6}`, et
`template_for()` (`types.rs:465-473`) n'est démenti par aucune ligne.

### `TEMPLATE_MELEE` = `minecraft:zombie` — **14**

Raid (7) : `barbarian`, `chiefbarbarian`, `mummy`, `pirate`, `chiefpirate`, `shieldmaiden`,
`norsemenchief`.
Camp (7) : `campbarbarian`, `campchiefbarbarian`, `campmummy`, `camppirate`,
`campchiefpirate`, `campshieldmaiden`, `campnorsemenchief`.
Composition : 8 `Role::Melee` + 6 chiefs, aucun archer, aucun spearman, 4 avec `movement_handler`.

### `TEMPLATE_RANGED` = `minecraft:skeleton` — **16**

Raid (8) : `archerbarbarian`, `amazon`, `amazonspearman`, `amazonchief`, `archermummy`, `pharao`,
`archerpirate`, `norsemenarcher`.
Camp (8) : `camparcherbarbarian`, `campamazon`, `campamazonspearman`, `campamazonchief`,
`camparchermummy`, `camppharao`, `camparcherpirate`, `campnorsemenarcher`.
Composition : **14 archers** (`archer: true`) + **2 spearmen** (`amazonspearman`,
`campamazonspearman`, qui ne sont pas `archer` mais `ranged()` par `Role::Spearman`,
`types.rs:607-609`), dont **4 chiefs archers** (`amazonchief`, `pharao` et leurs jumeaux) — les
quatre types qui portent un arc *et* une couronne.

### `TEMPLATE_DROWNED` = `minecraft:drowned` — **6**

Raid (3) : `drownedpirate`, `drownedarcherpirate`, `drownedchiefpirate`.
Camp (3) : `campdrownedpirate`, `campdrownedarcherpirate`, `campdrownedchiefpirate`.
Composition : **2 archers** (`drownedarcherpirate`, `campdrownedarcherpirate`), 2 chiefs, 2 mêlée,
2 `movement_handler`.

**Les deux comptes qui ne tombent pas juste, et pourquoi.** Le port compte **18** lignes `ranged()`
(16 archers + 2 spearmen) mais **16** lignes `skeleton` : l'écart de 2 est
`drownedarcherpirate` / `campdrownedarcherpirate`, deux archers que la règle « drowned gagne sur
ranged » (`types.rs:465-473`) envoie sur `drowned`. Et sur ces 16 lignes `skeleton` il n'y a que
**14 archers**, parce que les 2 spearmen y entrent par `Role::Spearman` sans porter le marqueur.
Aucun type sans template, aucun doublon.

### L'état vivant, qui contredit déjà la table

`data/minecolonies/horizon/entity_type/` porte les 36 fichiers (plus `citizen.json`), et **les 36
déclarent `minecraft:zombie`** — mesuré : `{minecraft:zombie: 36, minecraft:wandering_trader: 1}`.
Le dossier a son propre `RAPPORT.md` §0.3 qui explique ce choix (les deux autres valeurs ne
passent pas le chargeur). **Rien ne lit `Kind::template` hors de `types.rs`** (vérifié :
`rg '\.template\b' src/` ne rend que les templates d'*items*, de quêtes et `types.rs:1798`), donc
la contradiction est **latente, pas vivante** : elle n'a pas encore cassé un chargement, et elle
n'a pas encore produit un seul raider ranged.

---

## 2. Ce que le moteur fait de `template` : il le consomme, quatre fois

Le champ est `pub template: String` (`crates/horizon-mod-package/src/content/entity_type.rs:15-16`,
doc « one of [`super::ENTITY_TEMPLATES`] »). Les sept valeurs admises sont
`crates/horizon-mod-package/src/content.rs:728-736` (`snowball, cat, parrot, villager,
wandering_trader, wolf, zombie`) et les six vivantes `:745-751` (les mêmes moins `snowball`).

**1. À l'admission — refus nommé, paquet entier.** `content.rs:1328-1333` :
`if !ENTITY_TEMPLATES.contains(&file.template.as_str()) { return Err("{name}: template {..:?} is
not one of {ENTITY_TEMPLATES:?}") }`. Le refus cite le **fichier** fautif ; il remonte au
chargement du paquet, donc un seul `entity_type` hors liste et **les 36** ne se chargent pas.
`LIVING_TEMPLATES` tranche ensuite (`entity_type.rs:87-90`, `is_living`) : un template hors de
cette seconde liste serait traité comme un **projectile jeté** et devrait alors porter `item` et
`damage` (`content.rs:1334-1342`) — ajouter `skeleton` à la seule première liste ne suffirait pas.

**2. La ligne d'`entity-types.json` — taille, yeux, catégorie, attributs.**
`crates/horizon-client/src/mod_content.rs:1006-1030` (`entity_types_json`) : le type du mod reçoit
**une copie de la ligne de son template** (`rows.get(&t.template)`), avec `template` réécrit
(`mod_content/entity_sounds.rs:44`). Donc `width`, `height`, `eye_height`, `category`,
`fire_immune` et **tous** les attributs par défaut viennent du template ; le `attributes` du JSON
n'écrase que des ids que le template possède déjà, sinon **refus** nommé
(`mod_content/entity_sounds.rs:13-30`, « attribute {id} is not one of {template}'s »). Détail à
connaître : si le template n'a pas de ligne dans `entity-types.json`, le type est **sauté
silencieusement** (`:1019-1022`, `else { continue; }`) — sans effet ici, `skeleton`, `drowned` et
`zombie` ont tous les trois leur ligne.

**3. L'espèce du mob — buts, modèle, sons, animation.**
`crates/horizon-client/src/mobs.rs:446-456` : le nom du template est cherché dans `species::ALL`
(`mobs/species.rs`), et la définition trouvée **devient** le type du mob (modèle, texture, sons,
famille d'animation), puis `register` (`mobs/undead.rs:42`) installe les buts **de l'espèce**.
`Skeleton`, `Stray`, `Bogged`, `Parched`, `WitherSkeleton` (`species.rs:727-790`) et `Drowned`
(`:697-712`) sont tous dans `species::ALL` : **le côté jeu n'a aucune restriction sur ces deux
valeurs**, la restriction est uniquement celle des deux listes du paquet.

**4. La classe — ce que la sauvegarde et le réseau portent.**
`mobs/species.rs:7-16` (`class_id`) : pour un id de mod, la classe est celle du template
(`vanilla_id(self.species)`), et `EntityTypeKey` reste l'id du mod. Consommé par la sauvegarde
(`entity_nbt.rs:813`, « a content mod's living type saves as its template does », l'`id` écrit
restant le sien), par la synchronisation LAN (`game/network/lan/mod.rs:332`) et par les ombres
(`shadows.rs:88`).

**Ce qui découle de l'espèce, et qui compte pour la décision :**

| comportement | où | zombie | skeleton | drowned |
|---|---|---|---|---|
| brûle au soleil | `ai.rs:2586` + `species.rs:1557-1568` | oui | oui | oui |
| buts de l'espèce | `undead.rs:43-77` / `:148-189` / `:96-147` | mêlée | **arc** | trident + nage |
| tir à l'arc | `undead.rs:667-690` + `:934-984` | non | **oui** | non |
| trident | `undead.rs:326-338` (exige un trident en main) | non | non | oui |
| nage amphibie | `undead.rs:134-149` | non | non | **oui** |
| cible « seulement la nuit ou dans l'eau » | `undead.rs:190-200` | non | non | **oui** |
| `preferred_weapon_tag` | `equip.rs:335-344` | aucun | `skeleton_preferred_weapons` | `drowned_preferred_weapons` |
| équipement par défaut vanilla | `finalize.rs:1359-1398` | armure + arme rare | **arc forcé** (`:1393-1396`) | trident/fishing rod 10 % |
| table de butin | `drops.rs:723-734` | la sienne (`minecolonies:entities/<path>`) | idem | idem |

Les trois valeurs du port brûlent au soleil, parce que la balise `#minecraft:burn_in_daylight`
contient `zombie`, `skeleton`, `drowned` (mesuré dans les ressources :
`.local/horizon-client/26.3/data/minecraft/tags/entity_type/burn_in_daylight.json`). **Ce n'est
donc pas un critère de choix entre (a) et (b)** — c'est une dette commune aux trois, et Java ne
l'a pas (les raiders de MineColonies descendent d'`AbstractFastMinecoloniesEntity`, pas d'un
`Monster` vanilla : `api/entity/mobs/AbstractEntityMinecoloniesMonster.java:46`).

---

## 3. Ce qu'un archer perd en `minecraft:zombie` : exactement le tir

Ce que fait Java pour un raider ranged — c'est `RaiderRangedAI`, pas le but vanilla :

- `core/entity/mobs/registry/MobAIRegistry.java:54-55` : `RaiderMeleeAI` pour
  `!(mob instanceof IArcherMobEntity)`, `RaiderRangedAI` pour `mob instanceof IRangedMobEntity`
  (`IArcherMobEntity extends IRangedMobEntity`, `ISpearmanMobEntity extends IRangedMobEntity`) ;
  donc **18 types sur 36** tirent, et les **16 archers** ne frappent même pas au corps à corps
  (le mêlée est réservé à `!IArcherMobEntity`) — seuls les 2 spearmen font les deux.
- `api/entity/mobs/RaiderMobUtils.java:165-167` : l'archer reçoit `Items.BOW` en main.
- `RaiderRangedAI.java:38` `ATTACK_DELAY = 60`, `:43` `BOW_HOLDING_DELAY = 40`, `:171`
  `startUsingItem(MAIN_HAND)` — la corde est tendue avant le tir.
- `RaiderRangedAI.java:109` `CombatUtils.createArrowForShooter(user)` →
  `CombatUtils.java:46-70` : une **`MC_NORMAL_ARROW`**, ou `SPEAR`/`TRIDENT` selon l'objet en main.
- `:112` `arrowEntity.setBaseDamage(user.getAttribute(MOB_ATTACK_DAMAGE).getValue())` — les dégâts
  de la flèche sont **l'attribut du mod** `mc_mob_damage`
  (`RaiderMobUtils.java:45` : `RangedAttribute("mc_mob_damage", 2.0, 1.0, 20)`), pas la formule de
  l'arc.
- `:122` `setPierceLevel(2)` au-dessus de `ARROW_PIERCE_DIFFICULTY = 3.0`, `:126`
  `CombatUtils.shootArrow(arrowEntity, target, 10.0f)`, `:131` `SoundEvents.SKELETON_SHOOT`.
- `:150-152` `getAttackDistance() = 20.0 * max(difficulty, 2.0)` — **40 blocs** au minimum.

Ce que fait le moteur pour un mob de template `skeleton` :

- `undead.rs:148-189` installe `SkeletonWeapon` (priorité 4) — la porte
  `AbstractSkeleton.reassessWeaponGoal` : **arc si l'objet en main est un arc, mêlée sinon**
  (`undead.rs:707-720`, `holding_bow` `:788`) ;
- `undead.rs:934-984` `perform_ranged_attack` : `Arc` de `Projectile`, dégâts
  `power * 2 + triangle(difficulty * 0.11, 0.57425)`, `shoot_own(…, 1.6, 14 - 4 * difficulty)`,
  son `entity.skeleton.shoot`.

**Donc, sur `minecraft:zombie`, un archer du port perd :**

1. **le tir, entièrement** — il n'existe qu'un seul pipeline de tir de mob dans le moteur, et il
   est gardé par `m.species()` sur la famille `Skeleton` (`undead.rs:148`, `:707-720`). Aucune
   autre espèce ne tire ;
2. **la flèche** — pas de `Projectile::Arrow`, donc pas de `getProjectile` d'ammunition, pas de
   piqûre/`pierce`, pas de flèche plantée, pas de son de tir ;
3. **la distance** — Java tire à 40 blocs (`RaiderRangedAI.java:152`) ; une ligne zombie s'arrête
   à la portée de mêlée (`m.within_melee_range`, `goals.rs:736` pour la définition, `:1668` pour
   l'attaque) ;
4. **mais pas l'arc en objet** : le port le lui met dans la main (`equipment.rs:103`, 14 lignes) ;
   un zombie tenant un arc le **frappe** — `MeleeAttack` (`undead.rs:51`) → `do_hurt_target`
   (`combat.rs:55-76`) → `gear::attack_damage`, c'est-à-dire l'attribut vanilla
   `minecraft:attack_damage`, **3.0** sur la ligne zombie contre **2.0** sur celle du squelette
   (mesuré dans `.local/horizon-client/26.3/entity-types.json`), plus le modificateur de l'objet ;
5. **les attributs de base du template** ne changent presque rien : le port écrit lui-même cinq
   attributs au spawn (`spawn.rs:216-230` : `follow_range`, `movement_speed`,
   `minecolonies:mc_mob_damage`, `armor`, `max_health`). Restent au template : `attack_damage`
   (3.0 / 2.0), `step_height`, `knockback_resistance`… et la **taille** : zombie 0.6 × 1.95,
   yeux 1.74 ; skeleton 0.6 × **1.99**, yeux 1.74 (`entity-types.json`), donc 4 cm de hauteur de
   boîte en plus avec le squelette ;
6. **les sons** : `entity.zombie.*` au lieu de `entity.skeleton.*`, et surtout `sounds` du contenu
   ne sait remplacer que `ambient`/`hurt`/`death`/`step`
   (`content/entity_sounds.rs:6-15`) — **le son de tir n'est pas remplaçable** et n'existe que sur
   le chemin squelette (`undead.rs:991`).

Ce qu'il **ne** perd pas, contrairement à ce qu'on pourrait croire : le butin (table par id de
mod, `drops.rs:723-734`), la catégorie et le feu (`monster`, non immunisé, sur les trois lignes),
et l'`id` enregistré (toujours `minecolonies:<path>`).

**Et ce que le zombie ajoute, qu'il faut compter aussi** : `BreakDoor` (1), `AttackTurtleEgg` (4),
`MoveThroughVillage` (6) et surtout les **renforts** (`Zombie.hurtServer` →
`after_hurt`/`call_reinforcements`, `undead.rs:37-41`). Le squelette, lui, apporte `RestrictSun`
(2), `FleeSun` (3) et la peur des loups (`undead.rs:151-156`). Aucun des deux n'est Java : les
buts d'un template **s'ajoutent** aux buts du port, ils ne se retirent pas
(`horizon-mod-vocab/src/parts/entities.rs:133-142`), et un but de mod à priorité plus basse peut
seulement les **coiffer**.

---

## 4. Les trois options, leur coût, et la recommandation

### (a) Rabattre les 36 sur `minecraft:zombie`, écrire la perte dans `MANQUANT.md`

C'est déjà **l'état des 36 fichiers `data/`**. Coût : 0 code, 0 amont ; deux constantes à aligner
et un test à retourner (`types.rs:448-456`, `:1795-1814`), plus ~30 lignes dans `MANQUANT.md`.
Perte mesurée : les **16 types `skeleton`** deviennent des mêlées armés d'un arc, avec 40 blocs de
portée en moins et `AttackDamage` 3.0 au lieu d'une flèche ; les **6 `drowned`** restent des
zombies de terre alors que Java leur donne `getSwimSpeedFactor() = 3.0` et une navigation
`withWalkUnderWater` (`api/entity/mobs/drownedpirate/AbstractDrownedEntityPirateRaider.java:74-99`)
— **22 types sur 36** changent de comportement, dont les 4 chiefs archers et les 2 spearmen. C'est
une perte de comportement mesurable, donc **hors du champ de ce que cette mission autorise à
changer sans accord**.

### (b) Demander `minecraft:skeleton` et `minecraft:drowned` dans `ENTITY_TEMPLATES` (amont)

Coût réel, mesuré : **deux tableaux** dans un crate hors de ce dépôt
(`horizon-mod-package/src/content.rs:728-736` et `:745-751`), un paragraphe de doc
(`docs/modding/src/how-to/content-mods.md:552-570` nomme les six templates vivants) et un test.
`rg ENTITY_TEMPLATES` ne rend que ces quatre points d'appel : rien d'autre ne dépend de la liste.
**Le côté jeu est déjà prêt** : `species::ALL` porte `skeleton` (`species.rs:727-741`) et `drowned`
(`:697-712`) avec modèle, texture, sons, animation, `class_id`, buts, ligne d'`entity-types.json`
et entrée `#burn_in_daylight` ; le port a déjà 36 fichiers de contenu et une colonne `template`
qui attend ces deux valeurs.

Ce que ça rend : les **16** types `skeleton` retrouvent un **vrai `AbstractArrow`** (le seul que le
moteur sache faire tirer), les **2 spearmen** retombent d'eux-mêmes en mêlée grâce à
`reassessWeaponGoal` (`undead.rs:707-720` : pas d'arc en main → mêlée), et les **6 `drowned`**
gagnent la nage amphibie que Java leur donne. Restent deux dettes nommées, à porter au crédit de
T5, pas de cette ligne : la formule de dégâts de la flèche est celle du squelette vanilla et non
`mc_mob_damage`, et les 6 `drowned` héritent la garde `!daylight || cible dans l'eau`
(`undead.rs:190-200`) — annulable par un but de cible du port en priorité 0/1, pas supprimable.

### (c) L'autre voie que la lecture du moteur ouvre : un projectile de contenu

Un mod **ne peut pas** faire tirer une entité par l'API : un but de mod reçoit
`GoalContext::host() -> &dyn Host`, la vue **en lecture seule** (`entity/goals.rs:230-233`), et
`spawn_projectile_from_rotation` est une méthode de `&mut dyn ServerHost`
(`host/projectiles.rs:32-43`) ; `living_start_using_item`/`release_using_item` existent mais « a
mob's bow or trident has no release of its own » (`host/living.rs:655-668`). La seule écriture
accessible depuis un but est `move_to`/`look_at`/`set_target`/`jump` (`goals.rs:240-276`).

Il reste une recette : déclarer un `entity_type` de template `minecraft:snowball` (légal, dans les
7) porteur d'un `item` et d'un `damage`, et le tirer depuis un listener `entity_tick_post` — qui,
lui, reçoit `&mut dyn ServerHost` (`hooks/entity_tick_post.rs`). Coût : un type d'entité + un item
+ un hook par tick + l'IA de visée complète (T5), et le résultat **n'est pas une flèche** :
`ThrownItemRenderer`, gravité de boule de neige, pas de piqûre, pas de flèche plantée, pas
d'`AbstractArrow`. Plus cher que (b) pour moins fidèle, et ça contourne le sélecteur de buts
(priorités, verrous `MOVE`/`LOOK`) au lieu de s'y brancher.

### Recommandation : **(b)**

Trois raisons, dans l'ordre de poids :

1. **C'est le seul chemin vers un tir réel.** Le moteur n'a qu'un pipeline de tir de mob, gardé par
   la famille `Skeleton` ; ni (a) ni (c) n'en produisent un `AbstractArrow`.
2. **Le coût est en amont et minuscule** (deux tableaux + une doc + un test), alors que le côté
   jeu, le SDK et le port sont déjà alignés sur ces deux valeurs. Le port n'a rien à écrire : ses
   36 fichiers existent déjà, sa colonne est déjà remplie, `template_for` est déjà juste.
3. **(a) coûte 22 types sur 36** et (c) coûte plus cher pour un projectile qui n'est pas une
   flèche. Le seul argument de (a) — « ça charge aujourd'hui » — tombe dès que les deux valeurs
   sont admises.

**En attendant (b), ne rien changer** : la table et les fichiers `data/` se contredisent, mais rien
ne lit la colonne, donc il n'y a pas d'incendie. Si l'orchestrateur veut un état cohérent tout de
suite, la seule écriture honnête serait de **commenter** `TEMPLATE_RANGED`/`TEMPLATE_DROWNED`
comme « en attente d'admission amont », pas de les remplacer par `zombie` — remplacer effacerait
la mesure.

---

## 5. Prémisses vérifiées, et deux qui tombent

- **Vraie** : `ENTITY_TEMPLATES` n'a pas `skeleton` ni `drowned` (`content.rs:728-736`), et le
  test `types.rs:1795-1814` fige bien les trois constantes.
- **Vraie** : une déclaration de contenu qui suivrait `skeleton` ferait échouer **le paquet
  entier** (`content.rs:1328-1333`), pas seulement le fichier.
- **Fausse, et c'est la plus utile** : `MANQUANT.md` §5 point 1 laisse « un template copie-t-il la
  classe ? » en `a verifier`. **Réponse mesurée : oui**, la classe est copiée — `class_id()`
  (`species.rs:7-16`) rend l'id vanilla du template, la sauvegarde et le réseau le suivent
  (`entity_nbt.rs:813`, `lan/mod.rs:332`), et les buts/le feu viennent de l'espèce
  (`undead.rs:42`, `ai.rs:2586`). Un raider `minecraft:zombie` **brûle donc au soleil**, comme un
  `skeleton` et comme un `drowned` (balise `#burn_in_daylight`).
- **Fausse aussi** : les substituts proposés par `MANQUANT.md` §5.1 — `minecraft:vindicator` et
  `minecraft:pillager` — **ne sont pas dans `ENTITY_TEMPLATES` non plus**. Aucun des 7 templates
  légaux n'est un hostile qui ne brûle pas ; il n'y a pas de « un mot par ligne » possible.
- **`a verifier`, non tranché ici** : que le fork accepte la modification amont alors que l'API
  part en `horizon-rust/horizon#16941` ; et que la doc `content-mods.md` soit mise à jour dans la
  même PR (elle liste les six templates vivants en clair).

Je n'ai touché ni `types.rs`, ni le test, ni `data/`. Le seul fichier écrit est celui-ci, plus la
réponse reportée dans `MANQUANT.md` §5 point 1.
