# `scaling` dans les 33 `damage_type` — la contradiction, tranchée

Session : 18/11/2026. Dossier : `/workspace/port-minecolonies` (hôte :
`/home/zaccou/opencode-server/workspace/port-minecolonies`).
Référence Java : `/workspace/minecolonies-src` (clone superficiel, `HEAD` = `3438c06f`).
Référence moteur : `/workspace/horizon` (`HEAD` = `3540b64b6e` ; le commit épinglé par
`horizon-mod.toml`, `db7638b30c…`, n'est **pas** dans ce clone superficiel — les numéros de ligne
du moteur sont donc ceux de l'arbre présent, et peuvent avoir glissé de quelques lignes).

**Verdict : `always`.** Les 33 fichiers `data/minecolonies/damage_type/*.json` du port ont été
réécrits et sont maintenant **octet pour octet identiques au dump datagen versionné** du dépôt Java.
Le code Java (`DamageScaling.NEVER`) n'est pas ce que le joueur reçoit ; le dump est une sortie de
datagen **périmée sur 46 de ses 47 fichiers**, et c'est elle qui est empaquetée.

---

## 1. Les deux sources, citées

### 1.1 Le provider Java — `NEVER`

`/workspace/minecolonies-src/src/main/java/com/minecolonies/core/generation/defaults/DefaultDamageTypeProvider.java`

```
 29	    private static Map<ResourceLocation, DamageType> getDamageTypes()
 30	    {
 31	        return Map.ofEntries(
 32	                Map.entry(DamageSourceKeys.CONSOLE.location(), damage("console")),
...
 45	                Map.entry(DamageSourceKeys.AMAZON.location(), entityDamage(ModEntities.AMAZON)),
...
 85	                Map.entry(DamageSourceKeys.CAMP_SHIELDMAIDEN.location(), entityDamage(ModEntities.CAMP_SHIELDMAIDEN))
 86	        );
 87	    }
 88
 89	    @NotNull
 90	    private static DamageType entityDamage(@NotNull final EntityType<?> entityType)
 91	    {
 92	        return damage(entityType.getDescriptionId());
 93	    }
 94
 95	    @NotNull
 96	    private static DamageType damage(@NotNull final String msgId)
 97	    {
 98	        return new DamageType(msgId, DamageScaling.NEVER, 0.1F);
 99	    }
```

La ligne qui décide est **`DefaultDamageTypeProvider.java:98`**, et **toutes** les entrées des
lignes 32 à 85 passent par elle : soit directement (`damage(...)`), soit via `entityDamage(...)`
(`:90-93`) qui appelle `damage(...)` (`:92`). Il n'existe **aucun autre** constructeur de
`DamageType` dans l'arbre : `grep -rn "DamageScaling" --include=*.java` sur `src/` ne rend que deux
lignes, l'`import` (`:9`) et la ligne 98.

### 1.2 Le dump versionné — `always`

`/workspace/minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/damage_type/guard.json`

```
1	{
2	  "exhaustion": 0.1,
3	  "message_id": "entity.minecolonies.guard",
4	  "scaling": "always"
5	}
```

Mesure sur les **47** fichiers du dump (`grep -l` sur la valeur) :

```
always: 46
never:  1
```

Le seul `never` est **`pierce.json:4`** :

```
1	{
2	  "exhaustion": 0.1,
3	  "message_id": "entity.minecolonies.pierce",
4	  "scaling": "never"
5	}
```

*(format : `guard.json` et `pierce.json` n'ont pas de saut de ligne final — `tail -c 3 | xxd` rend
`22 0a 7d` pour les deux, et le fichier du port avait exactement la même forme, ce qui est conservé.)*

### 1.3 Ce que la divergence interne du dump prouve déjà

`pierce` = `never` et les 46 autres = `always`, **avec une seule fabrique** (`:96-99`) qui ne peut
produire qu'une valeur par exécution : **le dump n'est pas la sortie d'un seul run de datagen du code
actuel.** Au moins les 46 `always` sont périmés par rapport à `:98`, ou bien le code a changé après
le dernier run complet. C'est une preuve interne au dépôt, elle ne dépend d'aucune hypothèse sur le
build : les deux valeurs ne peuvent pas sortir du même `Map.ofEntries` en un run.

Chronologie cohérente avec les deux faits : `damage()` valait `ALWAYS` au moment du dernier run
complet (46 fichiers), puis la constante est passée à `NEVER`, puis `pierce` a été ajouté — et ce
fichier-là a été écrit avec la valeur neuve. Personne n'a relancé `runData` sur les 46 autres.
(L'historique git ne peut pas être consulté : clone superficiel, un seul commit.)

---

## 2. La méthode de datagen qui produit ce champ

- **Enregistrement du provider** : `src/main/java/com/minecolonies/core/event/GatherDataHandler.java:36`
  `generator.addProvider(event.includeServer(), new DefaultDamageTypeProvider(generator.getPackOutput(), event.getExistingFileHelper()));`
- **Quand il tourne** : `GatherDataHandler.java:15` — « This method is for adding datagenerators.
  this does not run during normal client operations, **only during building**. » — et `:17` :
  « `@param event` event sent when you run the **"runData"** gradle task ». Le provider n'est donc
  branché que sur `GatherDataEvent`, c'est-à-dire la tâche `runData`, jamais au chargement du mod.
- **Ce qui écrit le fichier** : `DefaultDamageTypeProvider.java:21` étend
  `net.minecraftforge.common.data.JsonCodecProvider<DamageType>`, et `:26` lui passe
  `PackType.SERVER_DATA, "damage_type", DamageType.CODEC` + la map. Les trois clés du JSON
  (`message_id`, `scaling`, `exhaustion`) sont celles du record `DamageType(msgId, scaling,
  exhaustion)` sérialisé par ce codec ; l'ordre alphabétique observé dans le dump vient de la
  sérialisation Gson/`JsonOps`, pas du provider.
  → **`a verifier`** pour le corps exact de `DamageType.CODEC` : le code de Minecraft n'est pas dans
  les arbres présents (`find / -name "DamageType.java"` : rien), je ne le cite donc pas. Ce qui est
  mesuré ici suffit : le dump porte les trois clés du record, avec `exhaustion: 0.1` = le `0.1F` de
  `:98` et `message_id` = le `msgId` de `:98`.
- **Rien ne réécrit ces fichiers ailleurs** : `grep -rn "damage_type" src/ --include=*.rs` côté port
  ne rend que `src/generation/{constants,tags}.rs` (les tags `minecraft:`, pas les définitions), donc
  aucun générateur Rust du port ne régénère ce dossier.

---

## 3. Laquelle des deux valeurs le joueur voit

### 3.1 La chaîne de preuves, du dépôt au jar

1. **Le dump est versionné, pas généré à la volée.** `git ls-files src/datagen/generated | wc -l`
   = **4839** fichiers suivis. `.gitignore` (59 lignes) ne contient **aucune** entrée pour
   `src/datagen/generated` — il ignore au contraire `src/main/resources/assets/minecolonies/lang/**`
   (`.gitignore:56`). Ces fichiers font partie du dépôt.
2. **Le contenu du mod n'existe QUE là.** `ls src/main/resources/data/minecolonies/` rend
   `citizennames colony crafterrecipes loot_modifiers structures study_items tags visitors worldgen`
   — **ni** `recipes`, **ni** `loot_tables`, **ni** `damage_type`, **ni** `advancements`, **ni**
   `researches`. Or `src/datagen/generated/minecolonies/data/minecolonies/` contient exactement
   `advancements colony compatibility crafterrecipes damage_type loot_tables recipes researches tags`
   (23,1 Mo). Un jar de MineColonies sans recettes ni tables de butin n'existe pas : ces dossiers
   sont donc nécessairement empaquetés **depuis l'arbre généré**.
3. **Le dump est une racine de ressources du source set `main`, prouvé par une exclusion.**
   `gradle.properties:83` :
   ```
   83	mainExcludedResources=assets/minecolonies/lang/manual_en_us.json;assets/minecolonies/lang/default.json;assets/minecolonies/lang/quests.json
   ```
   `manual_en_us.json` est dans `src/main/resources/assets/minecolonies/lang/` (mesuré : c'est le
   seul fichier de ce dossier), tandis que `default.json` et `quests.json` n'existent **que** dans
   `src/datagen/generated/minecolonies/assets/minecolonies/lang/` (mesuré : les deux seuls fichiers
   de ce dossier). Exclure `assets/minecolonies/lang/default.json` du source set principal n'a de
   sens que si **`src/datagen/generated/minecolonies` est une racine de ressources du source set
   principal**. C'est la preuve, depuis `gradle.properties` seul, que l'arbre généré part tel quel
   dans le jar (moins ces trois fichiers de langue).
4. **Le build LIT l'arbre généré, il ne le produit pas.** `gradle.properties:86-91` :
   ```
   86	usesMergableTranslations=true
   87	translationMergeSources[0]=src/main/resources/assets/minecolonies/lang/manual_en_us.json
   88	translationMergeSources[1]=src/datagen/generated/minecolonies/assets/minecolonies/lang/default.json
   89	translationMergeSources[2]=src/datagen/generated/minecolonies/assets/minecolonies/lang/quests.json
   90	translationMergeDestination[0]=src/main/resources/assets/minecolonies/lang/entries.json
   91	translationMergeDestination[1]=src/main/resources/assets/minecolonies/lang/en_us.json
   ```
   Deux fichiers du dump sont des **entrées** d'une tâche de fusion ; rien dans ce mécanisme ne
   régénère quoi que ce soit.
5. **Aucune étape de régénération n'est visible dans le dépôt.**
   - `build.gradle` fait **une ligne** : `apply from: 'https://raw.githubusercontent.com/ldtteam/OperaPublicaCreator/main/gradle/mod.gradle'` (`build.gradle:1`) ;
   - `settings.gradle:1-4` ne fait que fixer des propriétés Gradle et `rootProject.name` ;
   - les workflows ne contiennent aucune étape, seulement des appels à des workflows réutilisables :
     `.github/workflows/build.yaml:25` (`ldtteam/operapublicacreator/.github/workflows/gradle.build.yaml@main`)
     et `.github/workflows/release.yaml:19` (`…/gradle.publish.yaml@main`) ;
   - `gradle.properties:74` `usesDatagen=true` et `:99` `additionalModsInDataGen=structurize;domum_ornamentum`
     décrivent la configuration du run de datagen (qui exige un client/serveur Minecraft headless
     **et** deux mods supplémentaires), pas une étape du `build`.

### 3.2 Ce que je n'ai pas pu lire — et pourquoi le verdict tient quand même

Trois artefacts fermeraient le dernier trou (« le build relance-t-il `runData` dans le même dossier
avant d'empaqueter ? ») :

| Fichier qui trancherait | État |
| --- | --- |
| `gradle/mod.gradle` d'OperaPublicaCreator (appliqué par `build.gradle:1`) | **absent**, et jamais téléchargé : aucun réseau ; `find / -name mod.gradle` = 0 |
| `.github/workflows/gradle.build.yaml` de `ldtteam/operapublicacreator` (appelé par `build.yaml:25`) | **absent** (workflow distant) |
| un jar publié `minecolonies-1.20.1-*.jar` | **absent** : `find /home/zaccou /opt /srv /media /mnt -iname "*minecolonies*.jar"` = 0 ; `~/.minecraft/mods` existe et n'en contient pas |

Ces trois absences sont nommées ici parce que la seule hypothèse qui renverserait le verdict est
« le build relance `runData` dans `src/datagen/generated` avant de faire le jar ». Contre elle :
les points 2 à 4 ci-dessus montrent que l'arbre généré est consommé comme racine de ressources
statique (exclusion de fichiers + fusion de langue depuis ces chemins), et le point 5 qu'aucune
tâche de génération n'apparaît côté build dans ce qui est présent. Je retiens donc **le fichier
versionné est livré tel quel**, ce que le brief annonçait, et je le marque comme *établi par la
chaîne 1-5*, non comme *prouvé par le script de build*, qui n'est pas sur le disque.

**Le test d'une ligne qui trancherait définitivement**, si un jar passe un jour sur la machine :

```sh
unzip -p minecolonies-1.20.1-*.jar data/minecolonies/damage_type/guard.json
# "always"  → verdict de ce rapport confirmé
# "never"   → le build régénère : relire src/datagen/generated comme du bruit, et remettre "never"
```

### 3.3 Corroboration interne au port

Le port a déjà traité ce dump comme la source du **même** registre : ses trois tags de dégâts sont
des copies conformes du dump, y compris dans leurs références —

`data/minecraft/tags/damage_type/bypasses_armor.json:3-5` = `minecolonies:wakeywakey`,
`minecolonies:guardpvp`, `minecolonies:pierce` — identique octet pour octet à
`src/datagen/generated/minecolonies/data/minecraft/tags/damage_type/bypasses_armor.json`.
Les 33 `damage_type` étaient **la seule** partie de ce registre écrite depuis le Java. Les deux
sources du port se contredisaient donc entre elles, pas seulement avec le Java.

---

## 4. Ce qui a été écrit — 33 fichiers, une ligne chacun

Transformation : `"scaling": "never"` → `"scaling": "always"`, et **rien d'autre** — même indentation,
même ordre de clés, même absence de saut de ligne final. Fichiers :
`data/minecolonies/damage_type/*.json`, **33** au total.

Mesures après écriture :

```
fichiers traites: 33
always: 33  never: 0
identiques au dump (cmp -s, 33 paires): identiques=33  differents=0
sha256 (amazon.json, port) = sha256 (amazon.json, dump) = f44b03fd48fcccde3f6cbfe1eca640494a65a91d8db2a6e7cc83b15671ed1b70
```

Les 33 sont les **18** types de raiders (`DefaultDamageTypeProvider.java:45-65`, moins `mercenary`,
`spear`, `visitor`) et les **15** de camps (`:67-85`). Les 14 fichiers du dump listés ci-dessous
comme « absents » ne font pas partie de la mission et **n'ont pas été créés** (voir §6) :

```
console default despawn guard guardpvp mercenary nether pierce slap spear stuckdamage training visitor wakeywakey   (14)
```

Pourquoi `always` et pas `never`, en une phrase : le champ `scaling` du JSON n'est pas produit au
chargement du mod par `DefaultDamageTypeProvider.java:98` — il est lu depuis le fichier du datapack,
et le fichier livré est celui du dump versionné, qui dit `always` pour ces 33 types.

---

## 5. La conséquence en jeu

Le moteur lit le champ et **refuse** une valeur inconnue
(`crates/horizon-world/src/damage_source/resources.rs:140-145`), il ne la remplace pas par un défaut.
Les trois valeurs sont un enum (`crates/horizon-world/src/damage_source.rs:19-23`) et
`scores_with_difficulty` (`:253-261`) répond :

```
253	    pub fn scales_with_difficulty<W: SourceWorld<Entity = E>>(&self, w: &W) -> bool {
255	            Scaling::Never => false,
256	            Scaling::Always => true,
257	            Scaling::LivingNonPlayer => self.causing.is_some_and(|e| w.kind(e) == EntityKind::Living),
```

Le seul chemin de jeu qui consomme cette réponse est **la victime joueur** :
`crates/horizon-world/src/player_hurt.rs:53-63`

```
 53	    if w.scales_with_difficulty(s)? {
 54	        if w.difficulty(s)? == Difficulty::Peaceful {
 55	            damage = 0.0;
 56	        }
 57	        if w.difficulty(s)? == Difficulty::Easy {
 58	            damage = min(damage / 2.0 + 1.0, damage);
 59	        }
 60	        if w.difficulty(s)? == Difficulty::Hard {
 61	            damage = damage * 3.0 / 2.0;
 62	        }
 63	    }
```

(côté client : `crates/horizon-client/src/health.rs:1855-1862`, qui répond la même chose au même
chemin ; `grep -rn "scales_with_difficulty" crates` ne rend **aucun** autre appel de jeu — les
autres occurrences sont des fixtures d'exemple et la délégation de `server_player_combat.rs:346-350`.)

Conséquences concrètes, donc, **pour un joueur blessé par un raider MineColonies** :

| Difficulté | `always` (ce que le port fait maintenant) | `never` (ce qu'il faisait avant) |
| --- | --- | --- |
| Paisible | dégâts **0** | dégâts **pleins** |
| Facile | `d/2 + 1` (plafonné à `d`) | `d` |
| Normale | `d` | `d` |
| Difficile | `d × 1,5` | `d` |

Le cas qui se voit sans instrumenter quoi que ce soit est **Paisible** : avec `never`, un raid
continue de blesser et de tuer le joueur en Paisible ; avec `always`, non. Sur Normale, les deux
valeurs sont indiscernables — ce qui explique très bien qu'une divergence de cette taille ait pu
survivre des mois sans que personne ne la voie.

Ce que le champ **ne** change pas, mesuré : les dégâts subis par les **mobs et citoyens** (aucun
appel de `scales_with_difficulty` dans `living_hurt`), et l'`exhaustion` (`0.1`), lue séparément par
`food_exhaustion()` (`damage_source.rs:250-252`).

---

## 6. Effet de bord mesuré, non corrigé ici : 14 définitions absentes, dont 4 référencées par des tags livrés

Le port livre trois tags de dégâts qui nomment des types **qu'il ne définit pas** :

| Tag (fichier du port) | Ligne | Nomme |
| --- | --- | --- |
| `data/minecraft/tags/damage_type/bypasses_armor.json` | 3 | `minecolonies:wakeywakey` |
| idem | 4 | `minecolonies:guardpvp` |
| idem | 5 | `minecolonies:pierce` |
| `data/minecraft/tags/damage_type/bypasses_shield.json` | 3 | `minecolonies:pierce` |
| `data/minecraft/tags/damage_type/is_projectile.json` | 3-4 | `minecolonies:spear`, `minecolonies:pierce` |

Ces quatre types (`wakeywakey`, `guardpvp`, `pierce`, `spear`) n'ont pas de fichier dans
`data/minecolonies/damage_type/` du port. Je ne les ai pas créés : hors du jeu de fichiers de la
mission, et `pierce` demanderait sa propre décision (le dump le donne `never`, les 46 autres
`always`). À noter pour qui s'en occupera : `pierce` (`:43`), `spear` (`:61`) sont dans le provider
`DefaultDamageTypeProvider.java`, `wakeywakey` (`:42`) et `guardpvp` (`:38`) aussi — et le dump les
donne respectivement `never`, `always`, `always`, `always`.

Cela ne contredit pas `src/entity_mobs/RAPPORT_T2.md:73-84`, qui traite un autre trou (les 3 camps
noyés, qui n'ont **aucun** `damage_type` même en Java) : ce sont deux listes différentes.

---

## 7. Discipline de session

- **Aucune compilation, aucun `cargo`, aucun test Rust lancé** : la modification est du JSON pur, et
  la règle dure de la mission l'interdit formellement (`port-check` est laissé à l'orchestrateur).
- **Aucun `git add` / `commit` / `checkout`.**
- Fichiers écrits par cette session, et **uniquement** ceux-là — la règle « tu n'écris que dans
  `src/entity_mobs` » est levée par l'étape 3 de la mission, qui demande explicitement les 33
  fichiers de `data/minecolonies/damage_type/` et ce rapport à la racine :
  - `data/minecolonies/damage_type/*.json` — **33 fichiers**, une ligne changée chacun ;
  - `RAPPORT_DAMAGE_SCALING.md` — ce rapport.
- Rien dans `src/`, rien dans `assets/`, rien dans `lib.rs`/`Cargo.toml`, aucun fichier d'un autre
  agent touché.
