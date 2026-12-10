# MANQUANT — `src/camps`

Ce que cette tranche ne peut pas faire, et à qui appartient le trou.

**Résultat net : aucune primitive du SDK ne manque à cette tranche.** Le module
n'importe pas `mod_api` du tout — il lit trois modules du dépôt et rend des
valeurs (`&'static Kind`, `InitStats`, `Walk`, `Option<&Model>`, `Oeuf`). Les
quatre manques ci-dessous sont du **contenu** (`data/`) ou une **décision** qui
n'appartient pas au port.

---

## 1. Les primitives dont la tranche dépend — toutes présentes, aucune nouvelle

Mesuré, pas supposé. Aucune de ces lignes n'est dans `crates/` : elles existent
déjà et `cargo horizon-mod sdk diff` doit rester vide.

| Besoin | Primitive | Où |
| --- | --- | --- |
| la ligne d'un type dans la table des 36 | `entity_mobs::types::from_path(&str) -> Option<&'static Kind>` | `src/entity_mobs/types.rs:1345` |
| les stats d'un camp | `entity_mobs::stats::camp_stats(i32, Variant) -> InitStats` | `src/entity_mobs/stats.rs:615` |
| la boîte et la marche | `entity_mobs_behaviour::walk::{camp_box, camp_walk, CampFacts, CampMemory}` | `src/entity_mobs_behaviour/walk.rs:75`, `:87` |
| le maillage | `raider_models::from_layer(&str) -> Option<&'static Model>` | `src/raider_models/mod.rs` |
| les deux attributs fixes | `entity_mobs::constants::{FOLLOW_RANGE, FOLLOW_RANGE_MULTIPLIER, MOVEMENT_SPEED}` | `src/entity_mobs/constants.rs:183`, `:353`, `:188` |
| le délai de despawn d'un raid | `entity_mobs::constants::TICKS_TO_DESPAWN` | `src/entity_mobs/constants.rs:98` |

**Aucun `unwrap()` sur une donnée de fichier** : il n'y a aucune donnée de
fichier. Les 18 chemins et les 36 fichiers sont des littéraux compilés ; les deux
jointures qui pourraient échouer rendent un [`Refus`](#) nommé
(`chemin_inconnu`, `fichiers_absents`, `pas_un_camp`).

---

## 2. M-C1 — les `damage_type` des camps (15 fichiers `data/`) : **déjà listé ailleurs**

**Voulu.** Les 15 types de camp que `DefaultDamageTypeProvider.java:67-85`
enregistre : `campamazon`, `campamazonspearman`, `campamazonchief`, `campmummy`,
`camparchermummy`, `camppharao`, `campbarbarian`, `campchiefbarbarian`,
`camparcherbarbarian`, `camppirate`, `camparcherpirate`, `campchiefpirate`,
`campnorsemenarcher`, `campnorsemenchief`, `campshieldmaiden`.

**Ce qui existe.** `data/minecolonies/horizon/damage_type/` **n'existe pas**
(0 fichier).

**Qui le porte.** `entity_mobs/MANQUANT.md` §8, qui liste les **33** fichiers
(18 raids + 15 camps) avec leur contenu exact. Je ne recopie pas la liste : elle
est là-bas, et `camp::types_de_degats(Cote::Camp)` rend `(15, [les 3 noyés])` pour
qu'un test puisse constater l'état sans relire Java.

**Coût.** Les 3 pirates noyés de camp n'ont **aucun** type de dégâts, même dans
Java : `Kind::damage_type` rend `None` pour eux, et ce n'est pas un bug du port.

---

## 3. M-C2 — les 36 `entity_type` disent tous `minecraft:zombie` : une décision, pas un manque

**Mesuré le 23/11/2026 :** les 36 fichiers de
`data/minecolonies/horizon/entity_type/*.json` contiennent `{"template":
"minecraft:zombie"}` — les 18 de raid **et** les 18 de camp.

**Or** `entity_mobs::types::template_for` répond `minecraft:skeleton` pour 16
lignes (les archers et les deux lanciers qui ne sont pas noyés) et
`minecraft:drowned` pour 6. **22 lignes sur 36** sont donc en désaccord entre le
contenu et le code.

**Pourquoi ce n'est pas à moi.** `data/` n'est pas mon dossier (règle 1 de
l'`AGENTS.md`), et la divergence est **globale** : elle touche les 18 lignes de
raid autant que les 18 de camp. Le propriétaire est `entity_mobs` (T2), pas cette
tranche.

**Ce qu'il faut décider.** Soit les 22 fichiers sont mis à jour vers
`skeleton` / `drowned`, soit la colonne `template` de `KINDS` est alignée sur
`zombie` et son commentaire dit pourquoi. Un archer de camp dessiné et comporté
comme un zombie n'a **pas** de but d'arc : le camp perd ses 8 archers.

**Coût aujourd'hui.** Les 18 camps fonctionnent, mais 8 d'entre eux tirent à
l'arc en portant l'`entity_type` d'un zombie — ce que `Kind::template` contredit.

---

## 4. M-C3 — les 18 œufs d'invocation n'existent pas comme items

**Voulu.** 18 items, un par type de camp, dont les ids sont dans
`camp::OEUFS` (`apiimp/initializer/ModItemsInitializer.java:386-460`) :
`minecolonies:barbarianegg`, `minecolonies:barbarcheregg`,
`minecolonies:barbchiefegg`, `minecolonies:pirateegg`,
`minecolonies:piratearcheregg`, `minecolonies:piratecaptainegg`,
`minecolonies:mummyegg`, `minecolonies:mummyarcheregg`,
`minecolonies:pharaoegg`, `minecolonies:shieldmaidenegg`,
`minecolonies:norsemenarcheregg`, `minecolonies:norsemenchiefegg`,
`minecolonies:amazonegg`, `minecolonies:amazonspearmanegg`,
`minecolonies:amazonchiefegg`, `minecolonies:drownedpirateegg`,
`minecolonies:drownedpiratearcheregg`, `minecolonies:drownedpiratecaptainegg`.

**Ce qui existe.** Aucun : `data/minecolonies/horizon/item/` contient 116 fichiers
et **zéro** `*egg`.

**Ce qui manque pour les écrire.** Un `spawn_egg` est un item qui **fait
apparaître** une entité ; le vocabulaire d'item du dépôt déclare des items
(`data/minecolonies/horizon/item/*.json`) et un `entity_type` qui porte un
`template`, mais je n'ai trouvé aucun item du dépôt qui déclenche un spawn. Ce
n'est donc pas « écrire 18 JSON » : c'est une primitive d'item à trouver ou à
demander, et elle n'est **pas** dans le périmètre de cette tranche.

**Coût.** Sans œuf, les 18 types de camp n'ont **aucune** entrée dans le monde
(§5 du `RAPPORT.md`). Ils sont enregistrés, dessinés, équipés, et inatteignables.

---

## 5. M-C4 — comment un camp entre dans le monde : une décision d'orchestrateur

**Mesuré.** Java n'a **aucun** spawner de camp : ni classe, ni événement, ni
structure JSON ne nomme un id `camp*`. Les 18 types n'existent que par l'œuf
créatif. Un mod qui veut des camps peuplés doit donc **choisir** un déclencheur
que Java n'a pas.

**Les trois options, avec ce que chacune coûte :**

| Option | Ce qu'il faudrait | Coût |
| --- | --- | --- |
| le NBT des six structures de `data/minecolonies/structures/camps/` | rien : les mobs y sont déjà écrits en NBT, il suffit que le type existe | les six structures contiennent des types **de raid** ou des ids vanilla ; à vérifier structure par structure |
| une commande `/mc camp <peuple> <classe> <nombre>` | un verbe dans `run_mod_command` | une surface de commande neuve, donc une décision de produit |
| un événement de raid de camp | un `IColonyEvent` neuf | c'est le scénario « camp de raid » que Java n'implémente pas |

**Ce que cette tranche fournit pour n'importe laquelle des trois.** La table
complète des 18 cellules (`Troupe`), les stats exactes
(`camp_stats_pour(troupe, difficulté_monde)`), la boîte où le mob doit rester
(`camp_marche`), et le fait qu'il ne despawnera pas (`despawn_ticks(Cote::Camp)
== None`). Le déclencheur, lui, reste à décider.

---

## 6. M-C5 — les mobs posés par une structure ne passent pas par `finalize_spawn`

**Ce qui est fermé.** Un barbare de camp créé par le jeu (œuf d'apparition,
`/summon`, spawner — les sites que le hook du SDK liste) reçoit maintenant à la
création la vie, les dégâts et l'armure de `camp_stats` à la difficulté du
monde : `entity_mobs::spawn::finalize` écrit
`spawn::camp_attributes(kind, difficulté)` par `edits.set_attribute_base`, après
l'équipement (l'ordre du constructeur Java). Un raider de raid n'y est pas
touché.

**Ce qui ne l'est pas.** Les mobs qu'une génération de structure pose — et les
entités chargées du disque — ne déclenchent pas ce hook, donc ne reçoivent ni
l'équipement ni les attributs de camp : ils gardent les défauts du template.
Preuve, dans le hook du SDK lui-même
(`.horizon/sdk/api/crates/horizon-mod-vocab/src/hooks/finalize_spawn.rs:4`) :
« Nor for entities loaded from disk or structure mobs placed by world
generation », à côté de la liste des sites qui déclenchent (natural spawning,
chunk generation's animals, spawners, `/summon`, spawn eggs…). La pose par
structure est l'option 1 du §5 : si un jour les six structures de
`data/minecolonies/structures/camps/` peuplent des camps, leurs mobs
arriveront sans stats de camp, et il faudra une autre porte que `finalize` —
hors du périmètre de cette tranche.

---

## 7. Ce que je n'ai pas fait, volontairement

- **Aucun fichier dans `data/` ni `assets/`** — règle 1 de l'`AGENTS.md`.
- **Aucun hook** : ce module décide, il n'exécute pas (même doctrine que
  `entity_ai` et `entity_mobs_behaviour`).
- **Aucun doublon** : les 36 lignes de `KINDS`, les 10 variantes de `stats`, les
  six branches de `equipment`, les neuf maillages de `raider_models` et les cinq
  champs de `Hooks` de `fight` ne sont **pas** recopiés. Un test par famille
  vérifie que la jointure tombe juste (`tests::every_cell_resolves_on_both_sides`,
  `tests::the_nine_models_resolve_in_raider_models`,
  `tests::every_camp_variant_is_the_raid_variant_except_the_three_norsemen`).
