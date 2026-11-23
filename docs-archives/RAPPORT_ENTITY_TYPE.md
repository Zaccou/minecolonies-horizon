# Les 36 `entity_type` des raiders — ce qui a été écrit, et ce que ça coûte

Tranche : les déclarations de type d'entité des raiders (`MANQUANT.md` §4, `GAP_RAIDS.md:66-69`).
Rien n'a été compilé ni commité ; je n'ai écrit que dans ce dossier.

## 0. Trois prémisses du brief qui sont fausses sur cette machine

Elles ne changent pas la décision (le zombie reste le seul choix possible), mais elles changent
les chiffres cités, donc je les corrige au lieu de les recopier.

1. **`ENTITY_TEMPLATES` ne contient pas 4 templates, mais 7** —
   `crates/horizon-mod-package/src/content.rs:728-736` du dépôt du jeu présent ici :
   `minecraft:snowball`, `minecraft:cat`, `minecraft:parrot`, `minecraft:villager`,
   `minecraft:wandering_trader`, `minecraft:wolf`, `minecraft:zombie`. Le chemin cité par le brief
   (`crates/horizon-mods/src/content.rs`) n'existe pas, et le refus n'est pas à `:1059-1062` mais à
   `:1358-1361` (« `{name}: template {:?} is not one of {ENTITY_TEMPLATES:?}` »).
   **La conclusion tient quand même** : sur les 6 templates vivants (`LIVING_TEMPLATES:742-751`),
   `zombie` est le **seul** hostile ; `cat`, `parrot`, `villager`, `wandering_trader` et `wolf` sont
   passifs ou apprivoisables. Aucun `skeleton`, `drowned`, `vindicator` ni `pillager`.
2. **`citizen.json` n'a pas une seule clé, il en a deux** (`template` + `attributes`, voir le fichier).
   J'ai suivi la consigne explicite (« un fichier = le template, rien de plus ») et le bloc de
   `MANQUANT.md:158-160`, donc mes 36 fichiers ne sont pas littéralement de la même forme que
   `citizen.json`. Les attributs sont hérités du template (voir §4) et les vraies valeurs viennent
   d'`initStatsFor` (`MANQUANT.md:172-174`).
3. **`types.rs` porte déjà une colonne `template` qui vaut `skeleton` et `drowned`** —
   `src/entity_mobs/types.rs:448-456` (`TEMPLATE_MELEE`/`TEMPLATE_RANGED`/`TEMPLATE_DROWNED`), et le
   test `types.rs:1795-1814` la fige (`assert_eq!(TEMPLATE_RANGED, "minecraft:skeleton")`). Ces deux
   valeurs **ne sont pas** dans `ENTITY_TEMPLATES` : un fichier qui les suivrait ferait échouer le
   chargement du paquet entier (`content.rs:1358-1361`). Mes 36 fichiers ne suivent donc **pas** cette
   colonne. J'ai vérifié qu'aucun autre module ne lit `Kind::template` (grep hors `types.rs` : seuls
   les templates d'*items* ressortent), donc ce n'est pas encore un bug vivant — c'est une
   contradiction latente entre `types.rs` et le chargeur, et elle appartient à l'orchestrateur.

## 1. Les 36 fichiers, et les commandes qui l'ont vérifié

Contenu de chaque fichier, identique aux 36 (37 octets, 2 espaces d'indentation comme
`citizen.json`) :

```json
{
  "template": "minecraft:zombie"
}
```

`source` = les deux lignes de `types.rs` qui prouvent l'id Java : `registered` (l'appel `build(...)`
d'`EntityInitializer`) et `declared` (le champ de `ModEntities`). Les 18 ids de raid sont en plus
présents dans `data/minecolonies/tags/entity_types/raiders.json:3-20`.

### 18 types de raid

| id | fichier | source |
|---|---|---|
| `barbarian` | `barbarian.json` | `EntityInitializer.java:99-103` / `ModEntities.java:37` |
| `archerbarbarian` | `archerbarbarian.json` | `EntityInitializer.java:105-109` / `ModEntities.java:39` |
| `chiefbarbarian` | `chiefbarbarian.json` | `EntityInitializer.java:111-115` / `ModEntities.java:41` |
| `amazon` | `amazon.json` | `EntityInitializer.java:171-175` / `ModEntities.java:63` |
| `amazonspearman` | `amazonspearman.json` | `EntityInitializer.java:177-181` / `ModEntities.java:65` |
| `amazonchief` | `amazonchief.json` | `EntityInitializer.java:183-187` / `ModEntities.java:67` |
| `mummy` | `mummy.json` | `EntityInitializer.java:153-157` / `ModEntities.java:51` |
| `archermummy` | `archermummy.json` | `EntityInitializer.java:159-163` / `ModEntities.java:55` |
| `pharao` | `pharao.json` | `EntityInitializer.java:165-169` / `ModEntities.java:53` |
| `pirate` | `pirate.json` | `EntityInitializer.java:117-121` / `ModEntities.java:43` |
| `archerpirate` | `archerpirate.json` | `EntityInitializer.java:123-127` / `ModEntities.java:47` |
| `chiefpirate` | `chiefpirate.json` | `EntityInitializer.java:129-133` / `ModEntities.java:45` |
| `shieldmaiden` | `shieldmaiden.json` | `EntityInitializer.java:210-214` / `ModEntities.java:59` |
| `norsemenarcher` | `norsemenarcher.json` | `EntityInitializer.java:216-220` / `ModEntities.java:57` |
| `norsemenchief` | `norsemenchief.json` | `EntityInitializer.java:222-226` / `ModEntities.java:61` |
| `drownedpirate` | `drownedpirate.json` | `EntityInitializer.java:235-239` / `ModEntities.java:81` |
| `drownedarcherpirate` | `drownedarcherpirate.json` | `EntityInitializer.java:241-245` / `ModEntities.java:85` |
| `drownedchiefpirate` | `drownedchiefpirate.json` | `EntityInitializer.java:247-251` / `ModEntities.java:83` |

### 18 types de camp

Les 18 sont `camp` + le path du jumeau, et le préfixe **tient** — mais il n'est pas la règle :
la colonne `camp` est remplie depuis la **classe** de chaque `build(...)`, pas depuis le nom
(`types.rs:502-516` : famille abstraite `AbstractEntityMinecoloniesMonster` contre
`AbstractEntityMinecoloniesRaider`), et deux tests le verrouillent
(`every_camp_row_has_its_raid_twin_and_the_reverse`, `the_two_norsemen_asymmetries_are_the_opposite_way_round`).

| id | fichier | source |
|---|---|---|
| `campbarbarian` | `campbarbarian.json` | `EntityInitializer.java:255-259` / `ModEntities.java:89` |
| `camparcherbarbarian` | `camparcherbarbarian.json` | `EntityInitializer.java:261-265` / `ModEntities.java:91` |
| `campchiefbarbarian` | `campchiefbarbarian.json` | `EntityInitializer.java:267-271` / `ModEntities.java:93` |
| `camppirate` | `camppirate.json` | `EntityInitializer.java:273-277` / `ModEntities.java:95` |
| `camparcherpirate` | `camparcherpirate.json` | `EntityInitializer.java:279-283` / `ModEntities.java:99` |
| `campchiefpirate` | `campchiefpirate.json` | `EntityInitializer.java:285-289` / `ModEntities.java:97` |
| `campamazon` | `campamazon.json` | `EntityInitializer.java:291-295` / `ModEntities.java:101` |
| `campamazonspearman` | `campamazonspearman.json` | `EntityInitializer.java:297-301` / `ModEntities.java:103` |
| `campamazonchief` | `campamazonchief.json` | `EntityInitializer.java:303-307` / `ModEntities.java:105` |
| `campmummy` | `campmummy.json` | `EntityInitializer.java:309-313` / `ModEntities.java:107` |
| `camparchermummy` | `camparchermummy.json` | `EntityInitializer.java:315-319` / `ModEntities.java:111` |
| `camppharao` | `camppharao.json` | `EntityInitializer.java:321-325` / `ModEntities.java:109` |
| `campshieldmaiden` | `campshieldmaiden.json` | `EntityInitializer.java:327-331` / `ModEntities.java:115` |
| `campnorsemenarcher` | `campnorsemenarcher.json` | `EntityInitializer.java:333-337` / `ModEntities.java:113` |
| `campnorsemenchief` | `campnorsemenchief.json` | `EntityInitializer.java:339-343` / `ModEntities.java:117` |
| `campdrownedpirate` | `campdrownedpirate.json` | `EntityInitializer.java:345-349` / `ModEntities.java:119` |
| `campdrownedarcherpirate` | `campdrownedarcherpirate.json` | `EntityInitializer.java:351-355` / `ModEntities.java:123` |
| `campdrownedchiefpirate` | `campdrownedchiefpirate.json` | `EntityInitializer.java:357-361` / `ModEntities.java:121` |

### Les commandes, et leurs comptes

Les noms ne sont pas retapés : ils sont extraits de `KINDS`.

```sh
# 36 paths lus dans la table, jamais recopiés
awk '/^pub const KINDS/,/^];/' src/entity_mobs/types.rs | awk -F'"' '/path: /{print $2}' > /tmp/all36.txt
wc -l < /tmp/all36.txt                       # 36

# les 18 de raid de types.rs sont exactement ceux du tag
awk '/^pub const KINDS/,/^];/' src/entity_mobs/types.rs | awk -F'"' '/path: /{p=$2} /camp: false/{print p}' | sort > /tmp/raid_from_types.txt
grep -o 'minecolonies:[a-z]*' data/minecolonies/tags/entity_types/raiders.json | sed 's/^minecolonies://' | sort > /tmp/raid_from_tag.txt
diff /tmp/raid_from_types.txt /tmp/raid_from_tag.txt && echo IDENTIQUES   # IDENTIQUES
wc -l < /tmp/raid_from_types.txt             # 18
wc -l < /tmp/raid_from_tag.txt               # 18
```

```sh
cd data/minecolonies/horizon/entity_type
ls *.json | wc -l                            # 37  (36 + citizen.json)
ls *.json | grep -v '^citizen.json$' | sed 's/\.json$//' | sort -u | wc -l   # 36 ids distincts

# aucun id de raiders.json sans fichier
for id in $(grep -o 'minecolonies:[a-z]*' ../../tags/entity_types/raiders.json | sed 's/^minecolonies://'); do
  [ -f "$id.json" ] || echo "MANQUE $id"
done | wc -l                                 # 0

# aucun fichier hors de types.rs, et aucun path de types.rs sans fichier
ls *.json | grep -v '^citizen.json$' | sed 's/\.json$//' | sort > /tmp/have.txt
sort /tmp/all36.txt > /tmp/want.txt
comm -23 /tmp/have.txt /tmp/want.txt | wc -l # 0  (dans le dossier, inconnu de types.rs)
comm -13 /tmp/have.txt /tmp/want.txt | wc -l # 0  (dans types.rs, sans fichier)
diff /tmp/have.txt /tmp/want.txt && echo IDENTIQUES   # IDENTIQUES (36)

# forme exacte : les 36 sont octet pour octet le même JSON d'une seule clé
cmp -s <(cat barbarian.json) /tmp/ref.json && echo ok
python3 -c "..."                             # 36 JSON valides, clés = ['template'],
                                             # templates distincts = {'minecraft:zombie'}
```

Résultat : 36 fichiers, 36 ids distincts, 0 manquant, 0 en trop, 36/36 identiques au modèle,
une seule clé `template`, une seule valeur `minecraft:zombie`.

## 2. La divergence assumée

Les 36 fichiers déclarent un `minecraft:zombie`. Java, lui, a 18 classes concrètes distinctes par
côté, dont des squelettes et des noyés :

- **le contenu ne sait copier que le zombie** — `content.rs:728-736` (liste fermée),
  `content.rs:738-741` (« a type copying one is a mob of its template's class » : c'est la **classe**
  qui est copiée, pas seulement la forme) ;
- **et un type de contenu *est* son template, comportement compris** —
  `crates/horizon-client/src/mobs.rs:449-459` : « A content mod's living type … is its template's mob
  under its own id: the template's model, sounds and **behaviour** » ; la ligne de `entity-types.json`
  est celle du template, seules cinq clés sont remplacées (`mod_content.rs:1001-1011`,
  `mod_content/entity_sounds.rs:12-48`).

Conséquences, mesurées et non extrapolées :

1. **Un archer devient un zombie.** `TEMPLATE_RANGED` vaut `minecraft:skeleton` dans `types.rs:452`,
   mais `skeleton` n'est pas chargeable : les 12 archers et 2 lanciers sortent en `minecraft:zombie`.
   Leurs tirs viennent d'ailleurs, pas de la classe : un raider à distance tire un `AbstractArrow`
   (`RaiderRangedAI.java:106-123`) dont le type de dégât est celui de la flèche
   (`types.rs:584-589`), donc l'arc fonctionne — c'est l'apparence, la démarche et les sons qui sont
   ceux d'un zombie.
2. **Un zombie brûle au soleil, là où le raider Java ne brûle pas.** La chaîne, lue ligne à ligne :
   - `crates/horizon-client/src/mobs/species.rs:1557-1569` : l'étiquette `burn_in_daylight` contient
     `S::Zombie` (et `Skeleton`, `Drowned`…) ;
   - `crates/horizon-client/src/mobs/ai.rs:2594-2601` : `burn_undead` allume le mob (`ignite_for_ticks(160)`)
     dès que `burns_in_day` et `sun_burn_tick` sont vrais ;
   - côté Java : `AbstractEntityMinecoloniesRaider.java:44` étend `AbstractEntityMinecoloniesMonster`,
     qui étend `AbstractFastMinecoloniesEntity` (`AbstractEntityMinecoloniesMonster.java:46`), qui
     étend `PathfinderMob` (`AbstractFastMinecoloniesEntity.java:27`). Le mod ne redéfinit ni
     `isSunBurnTick` ni `burnUndead` (grep sur `src/main/java/com/minecolonies/` : **0** occurrence).
     Ce n'est pas une classe `Zombie`, donc pas de feu de jour.
3. **`minecolonies:drownedpirate` et ses deux jumeaux ne flottent plus comme des noyés** — même
   raison : `TEMPLATE_DROWNED` (`types.rs:456`) n'est pas chargeable, donc ils deviennent des zombies
   et ne nagent pas comme un `Drowned`. C'est la même divergence, vue depuis les trois lignes
   `drowned` de la table.

Ce que je **n'ai pas** fait, volontairement : je n'ai ajouté ni attribut, ni `shadow_radius`, ni
`sounds`. Les 36 reçoivent la ligne par défaut
(`core/MineColonies.java:222-258`, 36 `event.put` mesurés, `MANQUANT.md:172-174`) et les différences
viennent d'`initStatsFor` au spawn, déjà porté par `src/entity_mobs/stats.rs`.

## 3. Les deux sorties possibles, sans choisir à ta place

**(a) Un mixin natif qui neutralise le brûlement pour les types du mod.** C'est la voie que le port
emploie déjà pour atteindre le jeu privé (`horizon-mod.toml` → `[[native.loop]]`, et la route
`[[native.mixin]]` du manifeste). Coût en une ligne : un mixin de la route `burn_undead` /
`sun_burn_tick` conditionné à l'espace de noms `minecolonies:`, donc **lié au build exact du jeu**
et hors bac à sable, à refaire à chaque montée de build.

**(b) Demander à l'upstream d'élargir `ENTITY_TEMPLATES`** (skeleton, drowned, vindicator, pillager).
Coût en une ligne : une PR upstream (l'API est passée à `horizon-rust/horizon#16941`), et il faut
aussi une ligne de `LIVING_TEMPLATES` et une ligne `entity-types.json` par mob ajouté — donc
plusieurs fichiers et une revue, pour un gain qui n'arrive qu'une fois fusionné.

Les deux sont cumulables : (b) rend le port fidèle, (a) débloque aujourd'hui. Je ne tranche pas.

## 4. Ce que je n'ai pas pu vérifier

1. **Que le paquet se charge avec ces 36 fichiers.** Je n'ai lancé aucune compilation et aucun
   chargement (interdit par le brief) ; j'ai lu la liste blanche et la structure
   (`content/entity_type.rs:9-41` : `deny_unknown_fields`, `attributes` en `#[serde(default)]`) et
   j'en déduis qu'un fichier à une seule clé `template` passe. C'est une lecture, pas une mesure.
2. **Que le brûlement atteigne réellement un type `minecolonies:`** au spawn. La chaîne est lue de
   bout en bout (template → `species::ALL` → `burns_in_day` → `burn_undead`), mais je ne l'ai pas
   exécutée : aucune partie lancée, aucune trace de mob.
3. **La réconciliation entre `types.rs` et le chargeur.** La colonne `template` dit
   `skeleton`/`drowned` et un test la fige (`types.rs:1795-1814`) ; mes fichiers disent `zombie`.
   Je ne peux pas corriger `src/` (hors périmètre), donc les deux restent en désaccord et c'est un
   arbitrage à rendre : soit la colonne devient `zombie` partout, soit (a)/(b) ci-dessus la rend
   vraie.
4. **Que ces fichiers suffisent à faire apparaître un raider.** `MANQUANT.md:259-291` (M-9) mesure
   que `minecolonies:mc_mob_damage` n'est déclaré nulle part, donc `spawn_raiders` rend encore
   `Refusal::Attribute("minecolonies:mc_mob_damage")` et retire le raider **même avec les 36
   fichiers**. Le brief dit « sans ce fichier le type n'existe pas, donc `spawn_mob` le refuse » :
   c'est vrai, mais l'inverse n'est pas vrai — le fichier lève un refus, pas les deux.
