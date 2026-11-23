# MANQUANT — ce que l'API du SDK ne sait pas exprimer

Mesuré le 23/11/2026 sur l'arbre `horizon-f` (`crates/horizon-mod-vocab/src/parts/`,
`crates/horizon-mod-package/src/content/`, `crates/horizon-mod-vocab/src/host/`). Chaque entrée
dit **ce que je voulais faire**, la mesure qui l'interdit, et ce que le port fait à la place.
Rien de tout ceci n'est contourné en silence dans le code : les tables décrivent le Java, et la
ligne de ce fichier dit pourquoi le port ne peut pas encore le déclarer.

---

## M-1 — Pas de `width`/`height` sur un `entity_type` de contenu

**Ce que je voulais faire.** Déclarer la boîte des 36 raiders : **0,6 × 1,8**, la valeur que
Java passe à `.sized(...)` dans les 36 appels d'`EntityInitializer.java:103…361`
(`CITIZEN_WIDTH` / `CITIZEN_HEIGHT`, `api/util/constant/CitizenConstants.java:96`, `:92`).

**La mesure.** `horizon-mod-package/src/content/entity_type.rs:11-41` : la structure d'un
`entity_type` de contenu porte `template`, `shadow_radius`, `shadow_strength`, `item`, `damage`,
`attributes`, `passenger_attachments`, `sounds` — **aucune dimension**. Un type de contenu hérite
donc la boîte de son template. Les trois templates du port sont `minecraft:zombie`,
`minecraft:skeleton` et `minecraft:drowned` (`entity_mobs::types::template_for`) : leur boîte est
celle de vanilla, pas 1,8. (Le chiffre vanilla exact est à relire sur les sources 26.3 :
`.local/minecraft/26.3/sources/` n'est pas monté dans ce conteneur — je ne l'écris pas de
mémoire.)

**Ce que le port fait.** La table déclare la vraie valeur avec sa source
(`typedecl::RAIDER_SHAPE`, `width`/`height`), et le test
`the_box_is_the_citizen_box_not_the_zombies` la garde. Les `entity_type` JSON existants
(`data/minecolonies/horizon/entity_type/*.json`) portent leur template et rien d'autre : ils
hériteront donc une boîte trop haute d'environ 0,15 bloc. Un raider qui passe sous un plafond de
1,9 bloc passe là où Java le refuse.

**La seule voie qui a les dimensions.** `parts/entity_types.rs:151-163`,
`declare_general_entity(path, category, width, height, …)` — mais elle crée un type *général*
(charge utile, `GeneralSavePolicy`), pas une copie de la classe du zombie : un tel type n'a ni les
goals du zombie ni son comportement. Voir M-2 pour la catégorie.

---

## M-2 — `GeneralEntityCategory` n'a qu'un variant : `Misc`

**Ce que je voulais faire.** Déclarer `MobCategory.MONSTER`, comme les 36 `build(...)` de Java
(`EntityInitializer.java:100`, 36 occurrences mesurées).

**La mesure.** `parts/entity_types.rs:43-56` : `pub enum GeneralEntityCategory { Misc }` — un
seul variant, `#[non_exhaustive]`. Le `MobCategory` complet existe côté lecture
(`world/types.rs:720`, huit variants dont `Monster`) et se lit par
`Host::entity_classification` (`host/entities.rs:139`), mais **ne se déclare pas** : il n'y a
aucun paramètre `MobCategory` dans les deux chemins de déclaration de type.

**Ce que le port fait.** La catégorie survit par le **template** : un `entity_type` qui copie
`minecraft:zombie` est un monstre, parce que le zombie en est un. C'est une inférence, pas une
déclaration : rien dans le port ne dit `MONSTER`, et le jour où le template change, la catégorie
change avec lui. `typedecl::RAIDER_SHAPE.category` la consigne pour le rapport et pour les tests,
pas pour le registre.

---

## M-3 — Aucune déclaration d'événement sonore

**Ce que je voulais faire.** Déclarer les **15** événements que `ModSoundEvents.java:104-117`
enregistre — `mob.amazon.say|hurt|death` … `mob.pirate.*` — puis les brancher sur les trois slots
d'un type (`sounds.ambient`, `sounds.hurt`, `sounds.death`).

**La mesure.** Les slots, eux, existent (`horizon-mod-package/src/content/entity_sounds.rs:5-20`,
quatre clés `ambient`/`hurt`/`death`/`step`, chacune un id complet ou `"none"`). Ce qui n'existe
pas, c'est l'enregistrement de l'événement : aucun `declare_sound_event` dans
`parts/` ni dans `host/` (`grep -rn "sound_event" crates/horizon-mod-vocab/src` renvoie
`host/effects.rs:69` — une **lecture** de la liste — et les hooks `level_sounds`/`sound_events`).
Le seul chemin est `assets/<mod>/sounds.json`, accepté par la clôture du paquet
(`horizon-mod-package/src/manifest.rs:977-988` accepte `assets/` et `data/` comme pack de
ressources / datapack).

**Ce que le port fait.** `typedecl::SOUNDS` porte les 15 ids et leur banque, et les tests
constatent le fait qui compte : **les cinq familles pointent toutes vers les six fichiers
`minecolonies:mob/barbarian/*`**. Les 36 `entity_type` JSON n'ont aujourd'hui **aucun bloc
`sounds`** : ils joueront les sons du zombie. Écrire le `sounds.json` et les 36 blocs `sounds`
est un travail de `assets/` + `data/`, hors de mon périmètre d'écriture.

---

## M-4 — Aucune table de butin déclarable ; 18 fichiers de données à écrire

**Ce que je voulais faire.** Déclarer les 18 tables de `DefaultEntityLootProvider.java:44-176`
(une pool chacune, `rolls` 1 sauf `norsemenchief` à 2, poids, `quality`, `set_count` +
`looting_enchant` pour les flèches du pharaon).

**La mesure.** Il n'y a pas de `declare_loot_table` dans le contrat. Les tables sont des
**données** : `horizon-world/src/loot.rs:737` charge `data/<namespace>/loot_table/…` (dossier
**singulier** en 26.3), et un mod natif dispose en plus du hook `loot_table_load`
(`horizon-world/tests/it/native_load_hooks.rs:25`). Rien de tout cela n'est du ressort d'un
module wasm.

**Ce que le port fait.** `typedecl::LOOT` porte les 18 tables avec leur chemin, leurs poids et
leurs fonctions, chaque ligne renvoyant au `registerLoot(...)` qui la génère. Les 18 fichiers
`data/minecolonies/loot_table/entities/<path>.json` restent à écrire — hors de mon périmètre
(`data/`).

Deux points non vérifiés, à trancher à l'écriture des fichiers : le champ `quality` d'une entrée
et la fonction `minecraft:looting_enchant` avec un `count` uniforme (les flèches du pharaon). Si
le lecteur de butin d'Horizon ne les connaît pas, la conversion tombera en erreur nommée plutôt
qu'en silence — c'est au convertisseur de le dire.

---

## M-5 — Aucune récompense d'expérience par type

**Ce que je voulais faire.** Déclarer les **5 points** qu'un raider donne à sa mort
(`AbstractEntityMinecoloniesMonster.java:100` et `AbstractEntityMinecoloniesRaider.java:165`,
`BARBARIAN_EXP_DROP`).

**La mesure.** Rien ne déclare l'expérience d'un type. Ce qui existe est un **orb** :
`Host::set_experience_orb(id, value, count)` (`host/entities.rs:65-75`) écrit la valeur d'un orb
déjà présent. Aucune méthode ne dit « ce type donne N points », et aucun hook de mort ne les
émet.

**Ce que le port fait.** La valeur est consignée (`typedecl::EXPERIENCE` = 5, deux sources), et
un futur hook de mort devra créer l'orb lui-même. Aujourd'hui, un raider porté ne donne donc pas
ses 5 points.

---

## M-6 — `ICustomAttackSound` : pas un manque, une fausse piste

Consigné pour éviter de le re-porter comme un besoin. L'interface existe
(`api/entity/mobs/ICustomAttackSound.java:8`), mais **aucun mob ne l'implémente** : le seul
implémenteur est le trident-lance (`core/entity/other/SpearEntity.java:33`), et
`RaiderRangedAI.java:132` teste le **projectile**. Il n'y a donc rien à demander à l'API : mettre
un son d'attaque sur le raider serait un contresens de lecture, pas une fonctionnalité manquante.

---

## Récapitulatif

| # | ce qui manque | conséquence mesurable aujourd'hui |
| --- | --- | --- |
| M-1 | dimensions sur `entity_type` | boîte du template (vanilla) au lieu de 0,6 × 1,8 |
| M-2 | catégorie déclarable | `MONSTER` seulement par le choix du template |
| M-3 | déclaration d'événement sonore | 15 ids connus, 0 enregistré ; les 36 JSON sont muets |
| M-4 | table de butin déclarable | 18 tables décrites, 0 fichier écrit |
| M-5 | expérience par type | 5 points connus, jamais donnés |
| M-6 | — (fausse piste) | aucun coût |
