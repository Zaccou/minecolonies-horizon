# M-8a — les 33 `damage_type` des raiders

Tranche **M-8a** du lot raids : le contenu `data/` que `MANQUANT.md` §2 réclamait.
**33 fichiers écrits**, aucune compilation lancée, aucun `.rs`, ni `Cargo.toml`, ni `lib.rs`, ni `assets/`.

```
$ ls data/minecolonies/damage_type | wc -l
33
```

**Deux prémisses du brief sont fausses, et une troisième affirmation de `MANQUANT.md` l'est aussi.**
Elles sont en §1 à §3, chacune avec sa mesure : je ne les ai pas contournées en silence, et j'ai écrit
là où le moteur lit vraiment (ce n'est pas l'emplacement demandé).

---

## 1. Prémisse fausse nº1 — `data/minecolonies/horizon/damage_type/` est **refusé** par le chargeur

Le brief demande `data/minecolonies/horizon/damage_type/<id>.json`. Ce chemin ne peut pas charger :
`data/<ns>/horizon/` n'accepte que sept sortes de déclarations, et un fichier d'une autre sorte **fait
échouer le chargement du mod entier** (ce n'est pas un avertissement) :

```rust
// crates/horizon-mod-package/src/content.rs:1117   fn check(&mut self, manifest, declared)
//   :1135-1140  let Some(decl) = (owned && top == "data").then(|| rest.strip_prefix("horizon/")).flatten()
//   :1141-1162  parse("block") / ("item") / ("mob_effect") / ("creative_tab") / ("fluid") / ("entity_type") / ("menu")
//   :1163-1167  else => return Err(format!("{name}: data/{id}/horizon/ holds block/, item/,
//                     mob_effect/, creative_tab/, fluid/, entity_type/ and menu/*.json only"))
```

Un `damage_type/barbarian.json` tombe donc dans le `else` de `:1162`, et `Content::read` — appelé par
`Package::pack_directory` (`crates/horizon-mod-package/src/manifest.rs:1036`) puis par le jeu
(`crates/horizon-client/src/mod_content.rs:1-16`, « each mod's own `assets/` and `data/` files ») —
refuse le paquet.

**Ce que le moteur lit réellement** : le registre vanilla `data/<ns>/damage_type/*.json`, plus ses tags
`data/<ns>/tags/damage_type/*.json` :

```rust
// crates/horizon-world/src/damage_source/resources.rs:12   pub fn resource_files(root, kind)
//   :22-38  pour chaque dossier de data/<ns>/, json_folder::read(<ns>/<kind>)   // kind = "damage_type"
//   :197-208  pub fn with_packs(root, overlay)   // + les fichiers de packs de l'overlay
```

et un fichier `data/<ns>/…` qui **n'est pas** sous `horizon/` traverse `check` sans être examiné
(`content.rs:1135-1140` : `rest.strip_prefix("horizon/")` rend `None` → `continue`).

**Donc j'ai écrit `data/minecolonies/damage_type/<id>.json`**, à côté de `data/minecolonies/loot_table/`,
`recipe/`, `structure/` et `tags/` — la famille vanilla que `MANQUANT.md` §2.3 nommait déjà. Preuve que
ce chemin passe le contrôle, sans exécuter le moteur (§6.4 : rejeu statique de la boucle de `check` sur
les 21 306 fichiers du paquet) : **0 refus** parmi les 33 fichiers écrits.

> Reste vrai, et non mesuré par moi (pas d'exécution) : que le root de données du jeu reçoive bien les
> fichiers `data/` du mod à l'endroit que lit `resource_files`. C'est la même mécanique que
> `loot_table/` (146 tables réécrites dans ce dépôt), donc c'est très probablement vrai ; je ne l'ai pas
> observé à l'exécution. C'est le seul `a verifier` qui subsiste — voir §7.3.

## 2. Prémisse fausse nº2 — le `message_id` a des **points**, pas une barre oblique

`MANQUANT.md` §2.3 donne `"message_id": "entity.minecolonies/<path>"`. Faux, et ça casserait la
traduction du message de mort :

- Java passe `entityType.getDescriptionId()` (`DefaultDamageTypeProvider.java:90-93`), qui rend
  `entity.minecolonies.barbarian` — `entity.` + namespace + `.` + path, **des points** ;
- `RaiderMeleeAI.java:45` fait `.replace("entity.minecolonies.", "")`, donc la clé qu'il retire est bien
  la forme pointée ;
- la preuve indépendante est la table de langue du mod : `manual_en_us.json:385-387` porte
  `"death.attack.entity.minecolonies.barbarian"`, `…chiefbarbarian`, `…archerbarbarian` ;
- et le moteur construit la clé par concaténation nue :
  `crates/horizon-client/src/game/items/combat.rs:709` → `format!("death.attack.{}", def.0)`.

J'ai donc écrit `"entity.minecolonies.<path>"`, et **les 33 ids ont leur clé `death.attack…` dans la
langue du Java** (§5, dernière colonne) — aucun trou.

## 3. Il n'y a **aucun** JSON de `damage_type` à recopier, donc aucun SHA-256 de référence

Mesuré : `find /workspace/minecolonies-src/src/main/resources -type d -name damage_type` rend **rien**
(et `grep -rln damage_type src/main/resources` ne rend rien non plus). Le mod Java ne livre pas ces
fichiers : ils sont **générés au build** par datagen, `DefaultDamageTypeProvider` étant un
`JsonCodecProvider` (`DefaultDamageTypeProvider.java:21-27`), sorti vers `src/generated/resources`
absent de ce dépôt.

Il n'y avait donc rien à recopier ni à comparer octet pour octet : le contenu est **dérivé** des trois
paramètres du constructeur Java, et l'annexe A donne le SHA-256 des 33 fichiers que j'ai écrits, pour
que l'orchestrateur puisse vérifier qu'ils n'ont pas bougé.

## 4. Sur quoi je me suis aligné pour la forme

Deux références, lues (pas devinées) :

| Référence | Ce qu'elle donne |
| --- | --- |
| Les fichiers vanilla du moteur, `horizon/.local/horizon-client/26.3/data/minecraft/damage_type/*.json` | 2 espaces d'indentation, **clés triées** (`exhaustion`, `message_id`, `scaling`), pas de saut de ligne final — `mob_attack.json`, `arrow.json`, `generic.json` lus |
| `crates/horizon-world/src/damage_source/resources.rs:127-176` (`Definition::from_json`) | trois champs **obligatoires** `message_id`, `scaling`, `exhaustion` ; `scaling` ∈ `never` / `when_caused_by_living_non_player` / `always` (`:141-144`) ; `effects` optionnel, défaut `hurt` (`:146`) ; `death_message_type` optionnel, défaut `default` (`:154`) ; identifiant canonique exigé (`:137`) |

Contenu écrit, pour **chacun** des 33 (source de chaque constante en dessous) :

```json
{
  "exhaustion": 0.1,
  "message_id": "entity.minecolonies.barbarian",
  "scaling": "never"
}
```

| Clé | Valeur | Source Java |
| --- | --- | --- |
| `scaling` | `"never"` | `DamageScaling.NEVER`, `DefaultDamageTypeProvider.java:98` |
| `exhaustion` | `0.1` | `0.1F`, `DefaultDamageTypeProvider.java:98` |
| `message_id` | `entity.minecolonies.<path>` | `entityDamage(…)` → `entityType.getDescriptionId()`, `DefaultDamageTypeProvider.java:90-93` |
| `effects` | absent (= `hurt`) | défaut du record `DamageType`, non passé par `:98` |
| `death_message_type` | absent (= `default`) | idem |

## 5. Les 33 — compte **mesuré**, pas recopié

`grep -c 'Map.entry'` sur `DefaultDamageTypeProvider.java` = **47** entrées : 4 génériques
(`:32-35`), 7 de garde/mécanique (`:37-43`), **21** dans le bloc raids (`:45-65`) et **15** dans le bloc
camps (`:67-85`).

Les 21 du bloc raids ne sont pas 21 raiders : `MERCENARY` (`:54`), `SPEAR` (`:61`) et `VISITOR` (`:62`)
sont trois entités qui ne sont pas dans la table des 36 types de `src/entity_mobs/types.rs`.
**21 − 3 = 18**, plus **15** de camp = **33**. ✔

Contrôle croisé, fait par script : l'ensemble des 33 ids dérivés de Java est **égal** à l'ensemble des
33 `path` de `types.rs` dont `damage_registered` est `Some(…)` (36 lignes, 33 `Some`, 3 `None`) —
différence symétrique vide.

| # | `data/minecolonies/damage_type/<id>.json` | Entrée du provider | Constante de clé | Clé de mort (lang) |
| --- | --- | --- | --- | --- |
| 1 | `amazon` | `DefaultDamageTypeProvider.java:45` | `DamageSourceKeys.java:36` | `manual_en_us.json:1890` |
| 2 | `amazonchief` | `:46` | `:38` | `:1888` |
| 3 | `amazonspearman` | `:47` | `:37` | `:1889` |
| 4 | `archerbarbarian` | `:48` | `:28` | `:387` |
| 5 | `archermummy` | `:49` | `:35` | `:1878` |
| 6 | `archerpirate` | `:50` | `:31` | `:1130` |
| 7 | `barbarian` | `:51` | `:26` | `:385` |
| 8 | `chiefbarbarian` | `:52` | `:27` | `:386` |
| 9 | `chiefpirate` | `:53` | `:30` | `:1129` |
| 10 | `mummy` | `:55` | `:33` | `:1876` |
| 11 | `norsemenarcher` | `:56` | `:24` | `:1906` |
| 12 | `norsemenchief` | `:57` | `:23` | `:1905` |
| 13 | `pharao` | `:58` | `:34` | `:1877` |
| 14 | `pirate` | `:59` | `:29` | `:1128` |
| 15 | `shieldmaiden` | `:60` | `:25` | `:1907` |
| 16 | `drownedpirate` | `:63` | `:39` | `:2753` |
| 17 | `drownedarcherpirate` | `:64` | `:41` | `:2755` |
| 18 | `drownedchiefpirate` | `:65` | `:40` | `:2757` |
| 19 | `campamazon` | `:67` | `:44` | `:2971` |
| 20 | `campamazonchief` | `:68` | `:46` | `:2969` |
| 21 | `campamazonspearman` | `:69` | `:45` | `:2970` |
| 22 | `campbarbarian` | `:71` | `:53` | `:2960` |
| 23 | `campchiefbarbarian` | `:72` | `:54` | `:2961` |
| 24 | `camparcherbarbarian` | `:73` | `:55` | `:2962` |
| 25 | `campmummy` | `:75` | `:47` | `:2966` |
| 26 | `camparchermummy` | `:76` | `:49` | `:2968` |
| 27 | `camppharao` | `:77` | `:48` | `:2967` |
| 28 | `camppirate` | `:79` | `:56` | `:2963` |
| 29 | `camparcherpirate` | `:80` | `:58` | `:2965` |
| 30 | `campchiefpirate` | `:81` | `:57` | `:2964` |
| 31 | `campnorsemenarcher` | `:83` | `:51` | `:2973` |
| 32 | `campnorsemenchief` | `:84` | `:50` | `:2972` |
| 33 | `campshieldmaiden` | `:85` | `:52` | `:2974` |

(`:NN` en colonne 2 = `core/generation/defaults/DefaultDamageTypeProvider.java`, colonne 3 =
`api/util/DamageSourceKeys.java`, colonne 4 = `assets/minecolonies/lang/manual_en_us.json`, tous sous
`/workspace/minecolonies-src/src/main/`.)

### 5.1 Les trois qui ne sont **pas** écrits, et pourquoi ce n'est pas un oubli

`campdrownedpirate`, `campdrownedarcherpirate`, `campdrownedchiefpirate` : le provider n'a **aucune**
entrée de camp pour eux (les 15 du bloc `:67-85` sont toutes là ci-dessus), `DamageSourceKeys.java` n'a
aucune constante `CAMP_DROWNED*` (ses seules lignes noyées sont `:39-41`, les trois **raid**), et
`grep -rn 'CAMP_DROWNED' src/main/java/` ne rend que l'entité, son œuf et son renderer. Le brief est
explicite : pas d'id inventé.

**Ce que la mesure ajoute, et qui n'était pas dans `MANQUANT.md`** : le mod **a bien les trois messages
de mort de ces trois-là** — `manual_en_us.json:2975` (`campdrownedpirate`), `:2976`
(`campdrownedarcherpirate`), `:2977` (`campdrownedchiefpirate`). L'auteur Java a donc écrit la
traduction *et* oublié le type. C'est un défaut de Java, pas du port, et `types::Kind::damage_type()`
répond `None` pour ces trois-là pour cette raison — décision laissée à l'orchestrateur (§7.2).

## 6. Ce que j'ai vérifié, et comment (sans `cargo`)

Aucune compilation, comme demandé. Quatre contrôles reproductibles :

1. **Compte** : 33 fichiers, 33 ids dérivés de Java, 18 + 15 (script de parsing de
   `DefaultDamageTypeProvider.java` et de `DamageSourceKeys.java`).
2. **Égalité avec le consommateur** : ensemble des 33 ids Java == ensemble des `path` de `types.rs`
   avec `damage_registered: Some(…)` ; différence symétrique vide.
3. **Forme** : les 33 JSON parsent, ont exactement les clés `exhaustion` / `message_id` / `scaling`,
   `scaling == "never"`, `exhaustion == 0.1`, et `message_id == "entity.minecolonies.<nom du fichier>"`.
   Chaque id est canonique au sens de `resources.rs:137` (`minecolonies:<path>`).
4. **Chemin de contenu** : rejeu **statique** (Python, pas d'exécution du moteur) de la boucle de
   `Content::check` (`content.rs:1126-1167`) sur les 21 306 fichiers du paquet : 5 refus, **aucun des
   miens** — et ils sont tous les cinq des fichiers *déjà* présents, voir §7.1.

## 7. Ce qui reste ouvert

### 7.1 Un bloqueur qui existe déjà, hors de ma tranche : 5 fichiers sous `data/…/horizon/`

Le rejeu de §6.4 trouve 5 fichiers que `Content::check` **refuse**, donc un `cargo horizon-mod build`
les refusera aussi (`manifest.rs:1036` appelle `Content::read` avant de zipper) :

```
data/minecolonies/horizon/RAPPORT.md                          (tranche M-8b)
data/minecolonies/horizon/entity_type/RAPPORT.md              (autre tranche)
data/minecolonies/horizon/item/mod.rs                         (autre tranche)
data/minecolonies/horizon/textures/item/chiefsword.png        (tranche M-8b)
data/minecolonies/horizon/textures/item/pharaohscepter.png    (tranche M-8b)
```

Aucun n'est de moi, et je n'y ai pas touché. Les sorties honnêtes seraient : les `.md` vers la racine
du dépôt (c'est là que vivent déjà `RAPPORT_PORT_*.md`, `RAPPORT_DOMUM.md`, etc.), les textures vers
`assets/minecolonies/textures/item/` (le dossier existe et porte déjà les textures du port), le
`.rs` hors de `data/`. C'est un choix de qui possède ces fichiers — donc pas le mien.

**Conséquence pour mon rapport** : je ne l'ai pas écrit sous `data/minecolonies/horizon/` (le brief le
demandait) mais à la racine, `RAPPORT_M8A.md`. Deux raisons, la seconde mesurée : `data/…/horizon/RAPPORT.md`
est **déjà pris** par la tranche M-8b, et un `.md` de plus sous `horizon/` aurait ajouté un sixième refus.

### 7.2 Décision qui reste à l'orchestrateur : les trois camps noyés

Java n'a pas de type pour eux (§5.1) alors qu'il en a le message de mort. Deux issues, aucune inventée
par moi : écrire trois fichiers `campdrowned*.json` (le port serait **meilleur** que Java, et il faudrait
le dire), ou faire répondre `minecolonies:drownedpirate` aux trois. `MANQUANT.md` §2.2 pose déjà la
question ; ma tranche ne la tranche pas, elle la laisse avec une preuve de plus.

### 7.3 Le seul `a verifier` que je n'ai pas pu fermer

Que le root de données du jeu reçoive les `data/` d'un mod au point que lit `resource_files`
(`damage_source/resources.rs:12`). Le chemin est celui de `loot_table/` et des `tags/damage_type/` déjà
présents dans ce dépôt, et `mod_content.rs:1-16` décrit bien cet overlay, mais **je ne l'ai pas observé à
l'exécution** (pas de compilation, pas de jeu lancé). Test qui le ferme en une ligne : `entity_hurt` avec
`"minecolonies:barbarian"` répond `None` aujourd'hui, doit répondre un succès après chargement.

### 7.4 Un trou de langue, hors de ma tranche

`assets/minecolonies/lang/en_us.json` du port ne porte **aucune** des 33 clés
`death.attack.entity.minecolonies.*` (`grep -c` = 0), alors que le Java les a toutes. Tant que la langue
n'est pas fusionnée, le moteur affichera la clé brute (`combat.rs:709`). C'est du travail de `LANG_FUSION`,
pas du mien.

## 8. Ce que je n'ai pas fait

- Aucun `.rs`, aucun `Cargo.toml`, aucun `lib.rs`, aucun `assets/` — et **aucun fichier sous `src/`**,
  `MANQUANT.md` compris. Si `MANQUANT.md` §2.3 doit être corrigé (le `message_id` de §2 ici), c'est une
  écriture de l'orchestrateur.
- Aucun id inventé : les 33 viennent de `DefaultDamageTypeProvider.java`, chacun cité en §5.
- Aucun tag `data/minecolonies/tags/damage_type/` : le Java n'en génère pas pour ces types
  (`DefaultDamageTypeProvider` ne produit que les types), donc rien à porter. Ils ne sont membres d'aucun
  tag `#bypasses_armor` / `#is_projectile` et n'en ont pas besoin : ce sont des coups de mêlée.
- Aucune compilation, aucun `cargo`, aucune exécution du moteur.

---

## Annexe A — SHA-256 des 33 fichiers écrits

Aucun n'est recopié d'un fichier existant (§3) ; ces empreintes sont là pour constater qu'ils n'ont pas
bougé depuis ce rapport.

```
SHA256                                                              fichier (relatif à la racine du paquet)
f317d81954020c620a165d649c44ec03876cee2ca0f81df6241232dacb468554  data/minecolonies/damage_type/amazon.json
5ddeb2b660838ae1ebcc5302d18417702998f369c3430e1a670d8ff8832200ca  data/minecolonies/damage_type/amazonchief.json
1f19735cf6ed3482bc8e785328228637a809e01af1c55611925363b29ecd4489  data/minecolonies/damage_type/amazonspearman.json
fd709e14d3b738a71172f9cb0498277e8e10c0b57a358ab1932cf92ec55bb468  data/minecolonies/damage_type/archerbarbarian.json
63f7b777721554320d528b313904311e491a17d7d04d7b6c5893c91d9382ad15  data/minecolonies/damage_type/archermummy.json
b8dea0efafd7992d530465590780305ab840204880c10eb072588edbcbbb9d89  data/minecolonies/damage_type/archerpirate.json
78f4caf195c82f25a11789f99bc691f00542c9e052000e6296512da45d04bd36  data/minecolonies/damage_type/barbarian.json
0098696802ddf48fa585dc1af3a25a4057ef13d8f2946f24c5ec93768b37eb90  data/minecolonies/damage_type/campamazon.json
ae7be7737d962d3c87b1f753479f8056ba71777922ede48214074748a5a37c4b  data/minecolonies/damage_type/campamazonchief.json
b075c623563e7ff24a376d4937990f42c88371a5c3be046ded290bd74a3aa2f0  data/minecolonies/damage_type/campamazonspearman.json
fea30a3cad4ed30a465420c1bb84ecaa389bfa74ce191151ae4c0f71ee5cfbeb  data/minecolonies/damage_type/camparcherbarbarian.json
414836bb42a3f552318d4d2c0c5e24b1809efc58e208f78f63441566e509e156  data/minecolonies/damage_type/camparchermummy.json
a96f48ff9b676d93d4ac85e9c177eebada04c039aceff56da4b11cc17dda907c  data/minecolonies/damage_type/camparcherpirate.json
59b04fa221ee15ed35c9d4132fc33cdcde230c5d82abf12a0e48c2554033d7d7  data/minecolonies/damage_type/campbarbarian.json
b3f3dea2ab77e78615e77079ccd829d19d349640a4bef6e198abbeafeccc0c34  data/minecolonies/damage_type/campchiefbarbarian.json
ae1363459ec2d9adb6bac19427178745cd4af8f33ed035302ec444bf31176c68  data/minecolonies/damage_type/campchiefpirate.json
b231941d64f2d7f6508a2f7ce3d395d8a063f7763e00a405252f18e23add09dd  data/minecolonies/damage_type/campmummy.json
ff11405d0fd32a31378f7dde14ce85995db99a664f10f861d44ed82227922098  data/minecolonies/damage_type/campnorsemenarcher.json
54950da096aeb4209fd940ad4181c714c64e91e7dca6bd5b996528a76ece39c0  data/minecolonies/damage_type/campnorsemenchief.json
2a02a41c8ffa67fb20afc42c2931f4d3208d102892bee06a6057ceff35633db0  data/minecolonies/damage_type/camppharao.json
5358fc2dee8a6139855fcf67683dfce7a9ed373186a7aa93f8d632914e8c02a1  data/minecolonies/damage_type/camppirate.json
09e657498f966216e62ed05281a59ccb113e33136837f61378cc91086815b7ff  data/minecolonies/damage_type/campshieldmaiden.json
652b38830819e0e458f81b72990227b32ab127a3130e3943b9c69aef8aa2181a  data/minecolonies/damage_type/chiefbarbarian.json
9f6add7348bec1ed0ad1dac156b8bd982355a9b31b60eaabde5c8ea358871b92  data/minecolonies/damage_type/chiefpirate.json
00f30aaf97d9c4dea499b1eaebdfa62ea22a5ebe4f7155b760d97abf5a226a87  data/minecolonies/damage_type/drownedarcherpirate.json
bc90b8dd74e60e52f3a8782eb2b7eed142b26d27d8b89683d41f853c9e979a51  data/minecolonies/damage_type/drownedchiefpirate.json
caa13c29f615fa15266790287177bf906f2cc8b2b3d57ecf7eaddd9b1255aee8  data/minecolonies/damage_type/drownedpirate.json
75f03813e3b700f5597ad9143219bef0e5b193993e82cf5cd4d5c9e8a169ef11  data/minecolonies/damage_type/mummy.json
5a1f89a2ce5f2962e3a14fa5ea41cfea900f423f32793d9297d3617952626c01  data/minecolonies/damage_type/norsemenarcher.json
b4f790d51d881b0f5b0534c1fdf9070959f30876ae181d3c610c659f02c4096f  data/minecolonies/damage_type/norsemenchief.json
ab8622e74f50e25bb8cb1916f2c084a9728c35fab2c3f8035ee1c8a55873064b  data/minecolonies/damage_type/pharao.json
0f5c907d03496562574f38cebb595366027756b158358a25e3b095052d58fafe  data/minecolonies/damage_type/pirate.json
9cc7f0f89e1ec0a9c8c1491b9dde09a9aeac5afd2d47b40a555141c9733a2448  data/minecolonies/damage_type/shieldmaiden.json
```
