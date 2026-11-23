# `ancienttome` et `firearrow` — les deux objets que le butin des raiders citait sans qu'ils existent

Tranche : les deux identifiants `minecolonies:` présents dans `data/minecolonies/loot_table/entities/*.json`
et dans aucune déclaration du port. Mesures faites le 18/11/2026. **Aucun `cargo`, aucun build** ; aucun
`git add/commit/checkout` ; rien sous `src/`, ni `lib.rs`, ni `Cargo.toml`. Les seuls outils exécutés :
`python3 verifier.py --root .` (statique, lecture seule), `sha256sum`, `find`/`grep`, et un lecteur d'en-tête
PNG écrit à la main (PIL n'est pas dans ce conteneur).

**Réponse en une phrase : les deux déclarations manquantes existent maintenant
(`data/minecolonies/horizon/item/{ancienttome,firearrow}.json`), les textures sont copiées avec empreintes
identiques des deux côtés, et `verifier.py` passe de 122 à 103 erreurs — exactement les 19 dues à ces deux
objets, aucune autre. Quatre choses restent hors de mes dossiers, dont deux qui empêchent l'affichage.**

---

## 0. Ce que le brief suppose, et ce que le dépôt dit

### 0.1 Le chemin demandé pour les textures est **refusé par le chargeur** — je ne l'ai pas suivi

Le brief demande `data/minecolonies/horizon/textures/item/`. Mesuré : un fichier non-`.json` sous
`data/<ns>/horizon/` fait échouer `Content::read`, donc **le paquet entier ne se charge pas**.

Deux preuves indépendantes :

1. **Le code**, dans le clone upstream `~/horizon` (`75d8a7d7`, 13/11/2026),
   `crates/horizon-mods/src/content.rs` :
   - `:866-875` — un chemin `data/<ns>/horizon/…` dont `ns` n'est pas l'id du manifeste rend
     `Err("{name}: blocks, items, mob effects, fluids, entity types and menu types are declared in
     data/{id}/horizon/")` ;
   - `:877-907` — la liste blanche est `block/`, `item/`, `mob_effect/`, `fluid/`, `creative_tab/`,
     `entity_type/`, `menu/*.json` ; tout le reste tombe dans le `else` final :
     `Err("{name}: data/{id}/horizon/ holds block/, item/, mob_effect/, fluid/, creative_tab/,
     entity_type/ and menu/*.json only")`.
   - `check_path` (`:28-50`) impose `[a-z0-9_.-]` par segment — un `.png` passe ce filtre, mais échoue sur
     la liste blanche ci-dessus.
2. **La mesure d'une autre tranche, à la révision épinglée** : `RAPPORT_M8A.md` §7.1 rejoue
   `Content::check` sur les 21 306 fichiers du paquet et trouve **5 refus**, dont
   `data/minecolonies/horizon/textures/item/chiefsword.png` et `…/pharaohscepter.png`
   (`content.rs:1158-1166`). Les deux PNG déjà présents à cet endroit sont donc **déjà** un bloqueur ;
   en ajouter deux de plus aurait porté le compte à 7.

**Ce que j'ai fait à la place** : les textures vont dans `assets/minecolonies/textures/item/`, où vivent
déjà les 128 textures d'objets du port, et où `assets/minecolonies/…` est autorisé par le manifeste
(`namespaces = ["minecolonies"]` ; `content.rs:867` `owned`, `:869-870` `allowed`). **Aucun fichier n'a été
créé sous `data/minecolonies/horizon/textures/`.**

### 0.2 « ni declaration d item ni bloc » : exact — mais le module de code les connaissait déjà, et c'est lui qui a tranché mes valeurs

`data/minecolonies/horizon/item/` contenait 114 `*.json` et aucun `ancienttome.json` ni `firearrow.json` ;
aucun bloc ne porte ces noms. En revanche `src/items/mod.rs` (la table des **163 items** du port) portait
**déjà les deux lignes**, et c'est là que j'ai lu le gabarit et la pile au lieu de les deviner (§1.3).

Comptage refait fichier par fichier sur les 18 tables : **18/18 citent `minecolonies:ancienttome`**,
**1 seule** cite `minecolonies:firearrow` (`pharao.json:61`) —

```
amazon · amazonchief · amazonspearman · archerbarbarian · archermummy · archerpirate · barbarian ·
chiefbarbarian · chiefpirate · drownedarcherpirate · drownedchiefpirate · drownedpirate · mummy ·
norsemenarcher · norsemenchief · pharao · pirate · shieldmaiden
```

`ancienttome` est en plus l'entrée des cinq recettes d'enchanter (`data/minecolonies/crafterrecipes/
enchanter/tome1.json:11` … `tome5.json:11`) : le manque ne touchait pas que le butin.

### 0.3 « une propriete non surchargee est 64 » : vrai — mais le port a une règle plus fine, et elle s'applique

Le brief dit « une propriété non surchargée est 64 ». C'est vrai pour `ancienttome`, faux comme règle
générale de ce dépôt : `StackLimit` (`src/items/mod.rs:166-190`) distingue trois cas et **n'écrit jamais un
nombre que le Java n'a pas écrit** —

- `Fixed(n)` : le Java dit `stacksTo(n)` → le fichier porte `max_stack_size: n` ;
- `Damageable` : le Java dit `durability(n)` et pas de pile → pas de champ ;
- `EngineDefault` : le Java ne dit **rien** → le champ est **omis** et la valeur vient du gabarit.

La règle est vérifiable sur les fichiers déjà livrés : `mistletoe` et `clipboard` (`Fixed(64)`) portent
`"max_stack_size": 64` ; `adventure_token` et `spear` (`EngineDefault` / `Damageable`) n'ont **aucun**
`max_stack_size`. J'ai suivi cette règle — voir §1.3, où j'explique la correction que ça m'a value.

---

## 1. Ce que contient chaque fichier, et la ligne Java qui le justifie

### 1.1 `data/minecolonies/horizon/item/ancienttome.json`

```json
{
  "template": "minecraft:paper",
  "max_stack_size": 64
}
```

| Valeur | Source | Pourquoi |
| --- | --- | --- |
| id `minecolonies:ancienttome` | `ModItemsInitializer.java:255` — `registry.register(new ResourceLocation(Constants.MOD_ID, "ancienttome"), ModItems.ancientTome)` | identifiant exact, pas deviné |
| classe | `ModItemsInitializer.java:71` — `ModItems.ancientTome = new ItemAncientTome(new Item.Properties())` ; `ItemAncientTome.java:16` `extends AbstractItemMinecolonies` ; `AbstractItemMinecolonies.java:8` `extends Item` | objet nu : ni `ArrowItem`, ni armure, ni outil |
| `template: minecraft:paper` | **choix de contenu**, pas une règle Java — voir l'encadré ci-dessous | un `Item` pur, zéro composante ; même choix que les 3 voisins déjà livrés |
| `max_stack_size: 64` | `ItemAncientTome.java:25` — `super("ancienttome", properties.stacksTo(STACKSIZE))` ; `Constants.java:23` — `public static final int STACKSIZE = 64;` | **écrit dans le Java** (`Fixed(64)` dans `src/items/mod.rs:411`), pas un défaut subi |
| *pas de* `max_damage` | `ItemAncientTome.java:23-26` : aucune `durability(…)` | c'est un objet d'interface ; le Java ne lui donne aucune durabilité, je n'en invente pas |
| *pas de* dégâts d'arme | idem | ni `SwordItem` ni `TieredItem` |
| *pas de* composante d'éclat | `ItemAncientTome.java:49-52` — `isFoil` lit `TAG_RAID_WILL_HAPPEN`, posé par `inventoryTick` (`:28-47`) | c'est du **code**, aucune composante ne le porte (§4.2) |

> **Le gabarit de `ancienttome` est une décision d'asset, et je l'assume.** `src/items/mod.rs:447-452`
> (commentaire `RAPPORT.md` §4) refuse explicitement d'en choisir un : `ItemEntry::declaration()` rend
> `Err(Refusal::NoTemplate)` pour les 143 items dont la superclasse Java ne force rien, parce qu'« inventer
> `minecraft:paper` pour le presse-papier ferait passer une goût pour une règle ». Le refus est correct, mais
> une déclaration de contenu **exige** un `template` (`content::ItemFile.template` est un `String`,
> `content.rs:395`) : quelqu'un doit choisir. Le choix déjà fait trois fois dans ce dossier pour des objets
> nus est `minecraft:paper` (`clipboard.json`, `mistletoe.json`, `adventure_token.json`) — je m'aligne, et je
> le signale comme **choix**, pas comme source.

### 1.2 `data/minecolonies/horizon/item/firearrow.json`

```json
{
  "template": "minecraft:arrow"
}
```

| Valeur | Source | Pourquoi |
| --- | --- | --- |
| id `minecolonies:firearrow` | `ModItemsInitializer.java:263` — `registry.register(new ResourceLocation(Constants.MOD_ID, "firearrow"), ModItems.firearrow)` | identifiant exact |
| classe | `ModItemsInitializer.java:78` — `new ItemFireArrow(new Item.Properties())` ; `ItemFireArrow.java:17` — `extends ArrowItem` | c'est une flèche côté vanilla |
| `template: minecraft:arrow` | `ItemFireArrow.java:17` (superclasse `ArrowItem`) ; `src/items/mod.rs:447-452` — `held("firearrow", Category::Ammo, StackLimit::EngineDefault, "minecraft:arrow", "ModItemsInitializer.java:263")` ; `src/items/RAPPORT.md` §4 le liste parmi les **cinq** gabarits forcés par la superclasse Java | gabarit **imposé**, pas choisi |
| *pas de* `max_stack_size` | `ItemFireArrow.java:24-27` — `super(properties)`, aucune `stacksTo` ; `ModItemsInitializer.java:78` passe `new Item.Properties()` nu ; `src/items/mod.rs:448` = `StackLimit::EngineDefault`, dont `stated()` rend `None` (`:195-200` : « `None` is *ask the engine*, never *64* ») | **la valeur n'est pas écrite par le Java, donc le fichier ne l'écrit pas** ; le gabarit `minecraft:arrow` la fournit, et le moteur retombe dessus par défaut (`items.rs:904`, `unwrap_or(64)`). Même forme que `adventure_token.json`, autre item `EngineDefault` |
| *pas de* composante d'effet | `ItemFireArrow.java:30-33` `hasCustomEntity → true`, `:36-42` `createArrow` → `ModEntities.FIREARROW.create(worldIn)`, `:44-49` `createEntity` → idem | l'effet propre de cette flèche **est une entité**, pas une composante — et cette entité n'existe pas dans le port (§4.3) |

### 1.3 Raccordement à `src/items`, et la correction que ça m'a value

Le port a déjà une table de ses 163 items : `src/items/mod.rs`. Les deux lignes qui me concernent, lues
avant d'écrire :

```rust
// src/items/mod.rs:409-411
// `stacksTo(STACKSIZE)` in its own class (`ItemAncientTome.java:25`).
item("ancienttome", Category::Document, StackLimit::Fixed(64), "ModItemsInitializer.java:255"),

// src/items/mod.rs:446-452
// `extends ArrowItem` (`ItemFireArrow.java:17`).
held("firearrow", Category::Ammo, StackLimit::EngineDefault, "minecraft:arrow", "ModItemsInitializer.java:263"),
```

**Ce que j'ai corrigé grâce à elles.** J'avais d'abord écrit `"max_stack_size": 64` aussi pour `firearrow`,
en raisonnant « le Java ne surcharge rien, donc 64 ». C'est arithmétiquement vrai (le moteur applique 64,
`items.rs:904`) mais **contraire à la règle du dépôt** : `EngineDefault` veut dire « le Java ne l'a pas dit »,
et cette ligne du fichier serait une affirmation que la source ne porte pas. Ligne supprimée, comme pour
`adventure_token`. La pile reste 64 en jeu, par le gabarit — et le jour où quelqu'un voudra la changer, il
la changera au seul endroit qui la décide.

Symétriquement, `ancienttome` garde `"max_stack_size": 64` : là le Java **écrit** `stacksTo(STACKSIZE)`
(`ItemAncientTome.java:25`), c'est `Fixed(64)`, donc la valeur appartient au fichier.

### 1.4 Les deux fichiers passent-ils les règles du chargeur ?

Rejeu statique des contrôles de `Content::read` sur mes deux fichiers :

| Règle | Emplacement | `ancienttome` | `firearrow` |
| --- | --- | --- | --- |
| chemin `data/<ns>/horizon/item/<id>.json` | `content.rs:877-907` | ✅ | ✅ |
| `template` = id vanilla `minecraft:…` | `content.rs:1220-1225` | ✅ `minecraft:paper` | ✅ `minecraft:arrow` |
| `max_stack_size` dans `1..=99` quand présent | `content.rs:1226-1228` | ✅ 64 | — absent |
| `components` interdits sur les clés `max_stack_size`/`rarity` | `content.rs:1245` | ✅ aucune composante | ✅ aucune composante |
| mêmes clés qu'un item déjà accepté du dossier | `clipboard.json` (`Fixed(64)`) / `adventure_token.json` (`EngineDefault`) | ✅ même forme que `clipboard` | ✅ même forme que `adventure_token` |

Les deux JSON parsent (`json.load`) ; les clés sont exactement celles des voisins déjà livrés du même cas.

---

## 2. Les textures — empreintes des deux côtés

Copie **à l'identique** (aucun renommage, aucune retouche), de
`/workspace/minecolonies-src/src/main/resources/assets/minecolonies/textures/item/` vers
`assets/minecolonies/textures/item/`.

| Fichier source | Fichier livré | SHA-256 source | SHA-256 livré | Identique |
| --- | --- | --- | --- | --- |
| `ancienttome.png` | `assets/minecolonies/textures/item/ancienttome.png` | `97de4fd0e3439a5f7db758417be02ce604c15bf37ad813820fe9df2f471ed2ab` | `97de4fd0e3439a5f7db758417be02ce604c15bf37ad813820fe9df2f471ed2ab` | ✅ |
| `ancienttome.png.mcmeta` | `assets/minecolonies/textures/item/ancienttome.png.mcmeta` | `74ba2c6209db1d43f62e4a9fd7701c7ecda87d8c202a8c217459ac9cfd78624b` | `74ba2c6209db1d43f62e4a9fd7701c7ecda87d8c202a8c217459ac9cfd78624b` | ✅ |
| `magical_arrow.png` | `assets/minecolonies/textures/item/magical_arrow.png` | `8168894ea9ce1066ade0ce6cf81b00ac6588f673f838228ea0edcaab2615bf6d` | `8168894ea9ce1066ade0ce6cf81b00ac6588f673f838228ea0edcaab2615bf6d` | ✅ |
| `magical_arrow.png.mcmeta` | `assets/minecolonies/textures/item/magical_arrow.png.mcmeta` | `d947e6371a5bb46ab733722fac72f7aae2832fc94ecc8a1ab55c3e1471cbf4f4` | `d947e6371a5bb46ab733722fac72f7aae2832fc94ecc8a1ab55c3e1471cbf4f4` | ✅ |

Empreintes des deux JSON livrés, pour vérifier sans me relire :

```
b5f4d4c1c5716cd9fb1a34acc65905d09e3b94982092f1642356ab86967c987f  data/minecolonies/horizon/item/ancienttome.json
847e32103eb77148199bceffe04e4785f494e71844e2fc60936921c6d4acdd4f  data/minecolonies/horizon/item/firearrow.json
```

Dimensions et animation, lues dans l'en-tête IHDR et le `.mcmeta` :

| Texture | Taille | Images | `.mcmeta` | Boucle |
| --- | --- | --- | --- | --- |
| `ancienttome.png` | 16 × 192 px | 12 | `{"animation":{"frametime":2}}` | 24 ticks |
| `magical_arrow.png` | 16 × 96 px | 6 | `{"animation":{"frametime":1}}` | 6 ticks |

Les `.mcmeta` sont livrés parce que **sans eux un PNG de 192 px de haut s'affiche comme une seule image
étirée** : la texture est animée côté Java, elle doit le rester. Le port fait déjà ça pour cinq textures de
blocs (`assets/minecolonies/textures/block/liquid/liq1..4.png.mcmeta`,
`…/waypoints/waypoints.png.mcmeta`).

### 2.1 Le piège du renommage, ici à l'envers : `firearrow` n'a **pas** de texture `firearrow.png`

```
$ find src/main/resources/assets/minecolonies -name "ancienttome*" -o -name "firearrow*"
models/item/ancienttome.json
models/item/firearrow.json
textures/item/ancienttome.png
textures/item/ancienttome.png.mcmeta
```

Il n'existe **aucun** `firearrow.png` côté Java. Le modèle de l'objet pointe ailleurs
(`models/item/firearrow.json`) :

```json
{ "parent": "item/generated", "textures": { "layer0": "minecolonies:item/magical_arrow" } }
```

Donc la texture de l'objet `minecolonies:firearrow` est `magical_arrow.png`. **C'est pour ça que je l'ai
livrée sous ce nom et pas `firearrow.png`** : renommer aurait cassé le `layer0` du modèle sans qu'aucune
erreur ne s'affiche — exactement le piège que le brief signale. Le port connaît déjà cette indirection
ailleurs : `models/item/adventure_token.json` pointe `minecolonies:item/moneygold`, et `moneygold.png` est
bien le fichier présent.

`ancienttome` n'a pas ce détour : `models/item/ancienttome.json` → `minecolonies:item/ancienttome` →
`ancienttome.png`, même nom des deux côtés.

**Ne pas confondre avec les six textures d'entité.** `textures/item/magicalarrows/magical_arrow1..6.png`
sont les images du **rendu de l'entité** flèche enflammée, cyclées sur `tickCount % 6`
(`FireArrowRenderer.java:41`, repris dans `src/render/entities.rs:658-664`). Ce ne sont pas les textures de
l'objet : `magical_arrow.png` (16 × 96, 6 images, `.mcmeta`) est celle de l'objet en inventaire. Je n'ai
livré que celle de l'objet ; les six autres appartiennent à la tranche du rendu.

---

## 3. Mesure avant / après, avec le vérificateur du dépôt

`verifier.py` contrôle, entre autres, que chaque id cité par une table de butin est déclaré sous
`data/<ns>/horizon/{block,item}/<id>.json`. Trois passes, mêmes conditions :

| État | Erreurs | Occurrences `ancienttome`/`firearrow` |
| --- | --- | --- |
| avant mes deux fichiers | **122** | 19 |
| mes deux fichiers en place | **103** | **0** |
| mes deux fichiers retirés (contrôle) | **122** | 19 |

Delta exact : **−19 = 18 `ancienttome` + 1 `firearrow`**, et **aucune** autre variation. Les 103 erreurs
restantes sont d'autres chantiers (dossier de registre `items/` au pluriel, tags, trois tables de blocs
absentes) et **aucune ne me concerne**.

Reproductible sans rien compiler :

```bash
cd /workspace/port-minecolonies && python3 verifier.py --root . | tail -3
```

---

## 4. Ce qui manque encore pour que ces deux objets *servent* — hors de mes dossiers

Je n'ai pas le droit d'écrire ailleurs ; voici l'état exact, avec le contenu prêt à poser.

### 4.1 L'affichage : deux fichiers `assets/` manquants par objet (aucun des quatre n'existe)

Le port livre **quatre** pièces par objet : la déclaration `data/…/horizon/item/<id>.json`, la définition
d'objet 26.3 `assets/minecolonies/items/<id>.json`, le modèle `assets/minecolonies/models/item/<id>.json`,
la texture. Mesuré : `assets/minecolonies/items/` compte 195 fichiers et
`assets/minecolonies/models/item/` 164 — **ni `ancienttome` ni `firearrow` n'y figurent**. Sans définition
d'objet, l'objet existe au registre (le butin se résout, §3) mais s'affiche en **modèle manquant**.

Contenu exact, aligné sur les voisins (`mistletoe.json`, `clipboard.json`) :

```json
// assets/minecolonies/items/ancienttome.json
{ "model": { "type": "minecraft:model", "model": "minecolonies:item/ancienttome" } }

// assets/minecolonies/models/item/ancienttome.json
{ "parent": "minecraft:item/generated", "textures": { "layer0": "minecolonies:item/ancienttome" } }

// assets/minecolonies/items/firearrow.json
{ "model": { "type": "minecraft:model", "model": "minecolonies:item/firearrow" } }

// assets/minecolonies/models/item/firearrow.json
{ "parent": "minecraft:item/generated", "textures": { "layer0": "minecolonies:item/magical_arrow" } }
```

Les deux modèles sont la copie verbatim du Java (`models/item/ancienttome.json`,
`models/item/firearrow.json`) ; seul le `parent` est normalisé en `minecraft:item/generated` comme le fait
déjà `mistletoe.json` (le Java écrit `item/generated`). Le `layer0` de `firearrow` **doit** rester
`magical_arrow` (§2.1).

**Pourquoi je ne les ai pas écrits** : le brief limite mes écritures à `data/minecolonies/horizon/item/`,
aux textures et au rapport ; `assets/…/items/` et `models/item/` sont un autre chantier, visiblement en
cours (195 définitions pour 164 modèles — l'écart prouve que quelqu'un y travaille en ce moment). Écrire
dedans, c'est risquer d'écraser son travail.

### 4.2 `ancienttome` : l'éclat et le NBT de raid sont du code, pas du contenu

`ItemAncientTome.java:28-52` pose `TAG_RAID_WILL_HAPPEN` dans le tag de la pile à chaque tick d'inventaire
et s'en sert pour `isFoil`. Aucune composante de contenu ne porte ça. La table `src/items/mod.rs` connaît
l'objet (`:411`) mais ne fait que décrire ce qu'il est ; elle ne tick rien (son `declaration()` rend même
`Err(NoTemplate)` pour lui, §1.1). Conséquence en jeu, à ne pas surestimer : l'objet tombe, s'empile par 64,
s'affiche — mais **ne clignote pas** quand un raid est prévu. Le contrat manquant est un `inventory_tick`
avec écriture de NBT, qui n'existe pas dans `src/items` aujourd'hui.

### 4.3 `firearrow` : son entité n'existe pas dans le port

`ItemFireArrow` ne tire pas une flèche vanilla, il tire `ModEntities.FIREARROW`
(`ItemFireArrow.java:39`, `:48`), enregistrée côté Java en `EntityInitializer.java:189-194`
(`build(registry, "firearrow", EntityType.Builder.of(FireArrowEntity::new, MobCategory.MISC) … 0.5F, 0.5F …)`)
et rendue par `ClientRegistryHandler.java:278` (`FireArrowRenderer`). Or
`data/minecolonies/horizon/entity_type/` **ne contient aucun `firearrow.json`** (`ls | grep -i arrow` →
vide), alors que le rendu, lui, a déjà sa ligne (`src/render/entities.rs:158-172`). Donc la flèche enflammée
du pharaon ne peut pas exister telle quelle.

C'est un choix à trancher par l'orchestrateur, pas à contourner :

- soit déclarer `data/minecolonies/horizon/entity_type/firearrow.json` + le code du projectile ;
- soit assumer que `minecolonies:firearrow` reste un objet-flèche inerte, bon pour le butin seulement.

En l'état, `pharao.json:61` **donne bien l'objet** (c'était le but de la tranche), mais tirer avec n'a aucun
effet propre.

### 4.4 Un détail de butin qui n'est pas de moi

`pharao.json:40-63` porte un modificateur `minecraft:looting_enchant` qui n'a **aucun bras** dans le moteur
(`RAPPORT_BUTIN_RAIDERS.md` §6.2) ; le nom 26.3 est `enchanted_count_increase` avec un champ `enchantment`
obligatoire. Hors périmètre, signalé pour mémoire : ça ne change rien à l'existence des objets.

---

## 5. Ce que je n'ai pas touché

- `src/` en entier — aucun fichier, ni `lib.rs`, ni `Cargo.toml`, ni `src/items/`.
- `data/` hors `data/minecolonies/horizon/item/` : ni blocs, ni butin, ni recettes, ni `textures/` (§0.1).
- Les 114 déclarations d'objets existantes : aucune modifiée. Deux fichiers ajoutés, le dossier passe de
  114 à 116 `*.json`.
- `data/minecolonies/horizon/textures/item/chiefsword.png` et `pharaohscepter.png`, qui sont **déjà** un
  bloqueur (§7.1 de `RAPPORT_M8A.md`) : pas mes fichiers, ni déplacés ni supprimés. Mais tant qu'ils sont
  là, `cargo horizon-mod build` refusera le paquet — c'est le vrai bloqueur du moment, bien plus grave que
  l'affichage de deux objets. Même remarque pour `data/minecolonies/horizon/RAPPORT.md` et
  `data/minecolonies/horizon/entity_type/RAPPORT.md`, deux `.md` d'autres tranches qui violent la même
  règle : `find data -name "*.md"` les rend encore, et ils ne sont pas de moi.
- Aucun fichier non-`.json` sous `data/minecolonies/horizon/` : le rapport est à la racine du paquet, comme
  `RAPPORT_M8A.md` et `RAPPORT_BUTIN_RAIDERS.md`.
- `git status --porcelain` ne montre que mes sept fichiers en `??` :

```
?? port-minecolonies/data/minecolonies/horizon/item/ancienttome.json
?? port-minecolonies/data/minecolonies/horizon/item/firearrow.json
?? port-minecolonies/assets/minecolonies/textures/item/ancienttome.png
?? port-minecolonies/assets/minecolonies/textures/item/ancienttome.png.mcmeta
?? port-minecolonies/assets/minecolonies/textures/item/magical_arrow.png
?? port-minecolonies/assets/minecolonies/textures/item/magical_arrow.png.mcmeta
?? port-minecolonies/RAPPORT_ITEMS_BUTIN.md
```

---

## 6. Ce que je n'ai pas pu vérifier

### 6.1 Que `minecraft:arrow` porte bien 64 dans cette version du jeu

Les sources vanilla ne sont pas dans le dépôt (`Items.java`, `ArrowItem.java`, `Item.Properties` : absents
de `/workspace/minecolonies-src`, qui ne porte que MineColonies). Pour `firearrow`, la valeur n'est donc
**pas écrite** dans mon fichier : elle vient du gabarit, et le moteur retombe de toute façon sur 64 quand la
composante manque (`items.rs:904`, `unwrap_or(64)`). Je n'ai pas lu la source vanilla, et **je ne l'ai pas
vu s'afficher en jeu**.

### 6.2 Qu'un objet sans `assets/minecolonies/items/<id>.json` donne un modèle manquant et pas un plantage

C'est la lecture standard de 26.3 (définition d'objet absente = modèle introuvable), mais ce n'est pas
mesuré ici : aucune partie lancée. Test qui ferme la question quand le jeu tournera :
`give @s minecolonies:ancienttome` → violet/noir = §4.1 confirmé.

### 6.3 Un désaccord entre le code que je peux lire et la mesure de `RAPPORT_M8A.md`

Dans le clone `~/horizon@75d8a7d7`, `content.rs:866` définit `own = namespace == id` (id du manifeste =
`ported_minecolonies`) et `:871-875` refuse tout `data/<ns>/horizon/…` quand `own` est faux. Avec le
manifeste du port (`id = "ported_minecolonies"`, `namespaces = ["minecolonies"]`), **tout** le contenu
`data/minecolonies/horizon/` serait donc refusé — les 116 objets, les 86 blocs, les 37 types d'entité.

`RAPPORT_M8A.md` §7.1, lui, rejoue la vérification sur les 21 306 fichiers de la révision **épinglée** et ne
trouve que 5 refus : dans `db7638b3`, l'acceptation se fait donc forcément sur `owned` (ou équivalent). Je
tranche pour la mesure de M8A, seule faite à la révision que le paquet cible — mais **je ne peux pas lire ce
commit** (`git cat-file db7638b3` → `could not get object info`), donc je ne peux pas le prouver. Si le
paquet refuse un jour de se charger en annonçant « declared in data/ported_minecolonies/horizon/ », c'est
cette ligne-là : la cause serait le manifeste (`id` ≠ namespace), pas mes deux fichiers.

### 6.4 Ce que devient une pile dont l'id n'a pas de définition, au ramassage

Même angle mort que `RAPPORT_BUTIN_RAIDERS.md` §6.1 : le moteur construit la pile depuis la chaîne JSON sans
consulter le registre. Depuis cette tranche la question ne se pose plus pour ces deux ids, mais elle reste
ouverte pour `minecolonies:scroll_buff` (`chests/supplycamp.json`, `chests/supplyship.json`), même manque,
autre tranche.

### 6.5 La « source » du gabarit `minecraft:paper` pour `ancienttome` n'existe pas

Répété pour que ce ne soit pas noyé : pour 143 des 163 items, dont `ancienttome`, **aucune ligne Java ne dit
de quel objet vanilla la déclaration doit copier les composantes**. `minecraft:paper` est une convention de
ce port (trois voisins), pas une lecture. Si l'orchestrateur préfère un autre gabarit pour les objets nus,
c'est un changement d'une ligne ici et dans `src/items/RAPPORT.md` §4.
