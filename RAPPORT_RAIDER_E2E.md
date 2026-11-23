# Un raider de bout en bout — ce qui est prouvé, ce qui ne l'est pas

Tranche : test d'intégration `src/entity_mobs/e2e.rs` (+ une ligne `pub mod e2e;` dans
`src/entity_mobs/mod.rs`, + la section 12 de `src/entity_mobs/MANQUANT.md`). Mesures du 18/11/2026.

**Aucune compilation n'a été lancée par cette session** — règle dure : l'orchestrateur compile. Ce
rapport dit donc ce que le test **affirme** et contre quelle ligne Java, pas qu'il est vert.

---

## 0. En une phrase

Un `minecolonies:barbarian` est suivi de sa ligne d'enregistrement Java jusqu'aux cinq objets que sa
table de butin peut rendre, en passant par ses cinq attributs, son arme, un coup de joueur qui le
tue et sa mort annoncée à la colonie ; **deux étapes de la chaîne ne sont pas franchissables
aujourd'hui** — l'écriture de l'arme et le tirage du butin — et elles sont nommées avec la méthode
d'hôte exacte qui les débloquerait, pas contournées.

---

## 1. La chaîne prouvée

Le test est `entity_mobs::e2e::tests::a_barbarian_walks_from_its_java_row_to_its_loot_table`
(52 `assert*`), doublé d'un second raider réel,
`an_archer_barbarian_takes_the_bow_branch_and_scales_the_players_blow` (27 `assert*`), qui prend
l'autre branche d'arme de la même famille à un point où les cinq attributs sont tous non triviaux.

| Étape | Ce que le test vérifie | Contre quelle ligne Java | Statut |
|---|---|---|---|
| **1. La ligne de table** | `minecolonies:barbarian` = `EntityBarbarianRaider`, enregistré par `build(...)` | `apiimp/initializer/EntityInitializer.java:99-103` | vérifié |
| | la famille (`RaiderType.BARBARIAN`), le rôle (`IMeleeBarbarianEntity`), l'absence d'override `initStatsFor`, le côté raid | `AbstractEntityBarbarianRaider.java:44-48`, `EntityBarbarianRaider.java:11` | vérifié |
| | le routage de `spawn::finalize` (les deux premières instructions, sans hôte) | `spawn.rs:591-597` | vérifié |
| **2. Les attributs** | les **5** identifiants et leurs **5** valeurs | `RaiderMobUtils.java:71-72`, `Monster:245`, `:247-248`, `:250` | vérifié |
| | les constantes de tête (35, 0.25, 1, 10, 0.025, 2.0, 400, 3) | `RaiderConstants.java:46`, `:50`, `:55`, `:80-85` | vérifié |
| | la division **entière** `raidLevel / 400` (399 → 0 cran, 400 → 1) | `RaiderMobUtils.java:79` | vérifié |
| **3. L'arme** | la décision : `MAINHAND` = `stone_axe`, et la ligne de la branche | `RaiderMobUtils.java:157-160` | vérifié |
| | l'archer : `MAINHAND` = `bow` (l'archer passe avant tout le reste) | `RaiderMobUtils.java:165-167` | vérifié |
| | **l'écriture dans la main du mob** | `RaiderMobUtils.java:159` (`setItemSlot`) | **arrêt : M-11** |
| **4. Le coup qui le tue** | le refus d'un coup d'environnement par l'immunité de spawn | `AbstractEntityMinecoloniesRaider.java:430-433` | vérifié |
| | le coup de **joueur** qui passe (`else if`, sans consulter l'immunité) | `:451` | vérifié |
| | la mise à l'échelle `max(d, (d-min(d,7)) + min(d,7)*0.03*PVmax*(1+niv/5))` | `:469-473` | vérifié |
| | la menace `(int) damage` et la mise en échelle : 100 PV encaissent **114** | `AbstractEntityMinecoloniesMonster.java:304` | vérifié |
| | les épines et le campfire | `:462-465`, `Raider:453-457` | vérifié (présence) |
| **5. La mort** | `onEntityDeath(this, eventID)` quand la colonie existe | `Raider.java:415-423` | vérifié |
| | une seule fois (Java : `isDeadOrDying`), et rien sans colonie | `:419` | vérifié |
| **6. Le butin** | le chemin de table que le moteur dérive du kind | `drops.rs:723-735` = `DefaultEntityLootProvider.java:169-170` | vérifié |
| | `random_sequence`, 1 pool, `rolls` 1.0, `bonus_rolls` 0.0 | `DefaultEntityLootProvider.java:172-173` | vérifié |
| | les **6** entrées et leurs **6** poids | `DefaultEntityLootProvider.java:59-65` | vérifié |
| | les **11** bandes de tirage (0-79 rien, 80 diamant, 81-82 or, 83-87 fer, 88-93 pierre, 94-96 tome) | boucle du moteur `items.rs:2291-2305` | rejoué dans le test |
| | l'item de mod (`ancienttome`) et le template du kind (`zombie`) existent | `data/` par `include_str!` | vérifié |

**Compte des valeurs vérifiées une par une** : 5 identifiants d'attributs + 5 valeurs d'attributs
par raider (10 pour les deux raiders), 6 entrées × 2 (nom + poids) = 12 pour le barbare et 3 + 3 = 6
pour l'archer, 11 bandes de tirage + 5 bandes, 2 items de mod, 2 templates de kind, 1 `random_sequence`
par table. Les deux boucles d'attributs comparent **5 valeurs chacune**, ce que le compte
d'`assert*` (79 au total, 52 + 27) ne dit pas à lui seul.

### Ce qui n'est pas recopié du port

Aucune valeur attendue ne sort du port. Les constantes sont relues dans `RaiderConstants.java`
(chacune avec sa ligne dans le test), et les deux expressions — les cinq attributs et le coup du
joueur — sont **réécrites** dans `java_attribute_values` et `java_player_blow` à partir du Java. Un
`assert` rouge sur ce fichier dit donc « le port s'écarte du Java », jamais « le test a suivi le
port ». Deux détails de largeur sont nommés : `raidLevel / 400` est une division **entière**
(`int / int`), et `(1 + raiderDamageEnchantLevel / 5)` aussi — un niveau d'enchantement < 5 vaut
exactement le facteur 1.

---

## 2. Où la chaîne s'arrête, et pourquoi

### 2.1 L'écriture de l'arme — M-11 (faux hôte), pas un manque du port

Java écrit `mob.setItemSlot(EquipmentSlot.MAINHAND, new ItemStack(Items.STONE_AXE))`
(`RaiderMobUtils.java:159`). Le port écrit par `spawn::finalize` → `spawn::equip_unspawned`
(`spawn.rs:526-540` puis `:591-616`), qui a besoin de :

- `Host::item_key(&Identifier)` (`horizon-mod-vocab/src/host/items.rs:22`),
- `UnspawnedMobEdits::set_equipment(mob, slot, Option<ItemStack>)`
  (`entity/unspawned_mob.rs:56-61`) sur le chemin du spawn,
- `LivingRef::set_equipment` (`handle:LivingRef::set_equipment`) sur le chemin d'un mob déjà vivant.

`FakeHost` (`src/harness/host.rs`, dossier d'un autre agent) n'implémente **ni `ItemsHost` ni
`LivingHost`** : c'est exactement M-11 de `MANQUANT.md` §7. Le test vérifie donc la **décision**
(quel emplacement, quel item, quelle ligne Java) et le **routage** de `finalize` — qui sont purs — et
s'arrête au premier appel qui demanderait le registre. Il ne fabrique pas un faux `item_key`.

**Ce n'est pas un manque de production** : sur le vrai hôte, la route existe et écrit.

### 2.2 Le tirage du butin — M-19 (faux hôte), et le port n'a **pas** à le faire

Le tirage appartient au moteur, pas au mod : `LivingEntity.dropAllDeathLoot` en Java, et
`crates/horizon-client/src/mobs/drops.rs:512-560` puis `:723-735` dans Horizon, qui dérive
`{namespace}:entities/{path}` du **kind**. Un mod qui roulerait la table lui-même doublerait le
butin. La primitive `LevelRef::roll_loot` existe pour un autre usage (obtenir les piles sans les
jeter, `host/levels.rs:1129-1136`), mais `FakeHost` ne l'implémente pas plus qu'`item_key` : le test
rejoue donc la boucle du moteur (`items.rs:2291-2305`, poids absent = 1 à `:2200`) sur le **vrai**
fichier. C'est un oracle de test assumé, pas une fonction du port — la méthode d'hôte qui le
remplacerait est écrite dans `MANQUANT.md` §12.2.

### 2.3 L'apparition elle-même — rappel M-9 + M-11

`spawn::spawn_raiders` (`spawn.rs:341-408`) est inobservable de bout en bout pour deux raisons
mesurées, déjà nommées :

1. `spawn.rs:444` appelle **`host.attachments()`** en premier pour un barbare (`coin_matters` est
   faux, donc pas de tirage de capitaine) — méthode absente du faux hôte (M-11) ;
2. même avec un hôte complet, `spawn.rs:453-464` écrit `minecolonies:mc_mob_damage`, que **rien
   n'enregistre** (M-9) : `spawn_raiders` rendrait `Refusal::Attribute("minecolonies:mc_mob_damage")`
   et retirerait le raider.

Le test part donc de `spawn::stats_for` + `spawn::attributes`, qui sont l'arithmétique exacte de
`:458-473`, et l'écrit au lieu de le simuler.

---

## 3. Trois corrections de fait, et une prémisse du brief qui est fausse

1. **Le brief nomme `DefaultEntityBootProvider`.** Cette classe n'existe pas : `find` sur
   `minecolonies-src` rend `DefaultEntityIconProvider`, `DefaultEntityLootProvider` et
   `DefaultEntityTypeTagsProvider`. Le fournisseur de butin des raiders est
   **`core/generation/defaults/DefaultEntityLootProvider.java`**, et c'est lui que le test cite
   (`:59-70`, `:169-173`).
2. **`message_id` d'un `damage_type` : des points, pas une barre oblique.**
   `MANQUANT.md` §2.3 écrivait `entity.minecolonies/<path>` ; `EntityType.getDescriptionId()` rend
   `entity.minecolonies.barbarian`, et `DefaultDamageTypeProvider.java:89-93` passe cette clé telle
   quelle à `new DamageType(...)` (`:98`). Les 33 fichiers du dépôt portent des points, et le test
   le vérifie sur `barbarian` (`message_id` = `entity.minecolonies.barbarian`). La note est corrigée
   au §2.3, la mesure est en §12.4.
3. **Les manques de contenu de `MANQUANT.md` §3, §4 et M-8b sont fermés** — mesuré, pas supposé :
   `data/minecolonies/damage_type/` = **33** fichiers (18 raid + 15 camp),
   `data/minecolonies/horizon/entity_type/` = **37** (36 raiders + `citizen.json`),
   `chiefsword.json` et `pharaoscepter.json` existent. Le test les lit par `include_str!`, donc une
   suppression casse la compilation au lieu de vider un butin en silence.
4. **Le trou de `MANQUANT.md` §2.2 est toujours ouvert, et il est chez Java** : les trois
   `campdrowned*` n'ont pas de `damage_type` (15 entrées de camp, aucun noyé). Rien n'a été inventé ;
   `Kind::damage_type()` répond toujours `None` pour ces trois lignes.

---

## 4. Ce qui reste faux ou non prouvé

| Point | État | Pourquoi |
|---|---|---|
| L'arme est **écrite** sur le mob | non prouvé | `FakeHost` n'a ni `item_key` ni `living` (M-11) |
| Le raider **apparaît** (`spawn_raiders`) | non prouvé | `host.attachments()` absent (M-11) + `mc_mob_damage` non déclaré (M-9) |
| Le **tirage** de la table par le moteur | non prouvé | `level_roll_loot` absent du faux hôte (M-19) ; la boucle est rejouée à la main |
| Le raider **brûle au soleil** | dette connue | le template `minecraft:zombie` est dans `#minecraft:burn_in_daylight`, Java ne l'est pas (déjà nommé dans `MANQUANT.md` §5.1) |
| Les **dégâts infligés** par le raider (mêlée, tir) | hors tranche | c'est T5 (combat) ; le test ne couvre que les dégâts **reçus** |
| Le **butin du chef** et du capitaine pirate | hors test | le barbare et l'archer suffisent à prouver la jointure ; les 18 tables existent et sont vérifiées valeur par valeur dans `RAPPORT_BUTIN_RAIDERS.md` |

### 4.1 Une divergence observée hors test, dans un fichier d'un autre agent

Les **33** fichiers `data/minecolonies/damage_type/*.json` de l'arbre de travail portent
`"scaling": "always"` (mesuré : `grep -l '"scaling": "always"' | wc -l` = 33, `"never"` = 0), alors que
Java écrit `new DamageType(msgId, DamageScaling.NEVER, 0.1F)`
(`core/generation/defaults/DefaultDamageTypeProvider.java:98`). `ALWAYS` fait suivre les dégâts la
difficulté du jeu, `NEVER` non : ce n'est pas une question de forme. **Ce n'est pas mon fichier et le
test ne l'affirme pas** — un `assert` sur une donnée qu'un autre agent réécrit en ce moment rendrait
le test rouge pour son travail — mais l'orchestrateur doit le voir : soit les 33 reviennent à
`"never"`, soit la divergence est assumée et écrite quelque part.

**Ce que le test ne fait pas, volontairement** : il ne modifie aucun fichier de `data/`, il ne
déclare aucun attribut, il ne touche ni `src/harness/` ni `lib.rs`, et il n'ajoute aucune dépendance
(le JSON se lit avec `mod_api::serde_json`, déjà utilisé par `src/generation/json.rs`).

---

## 5. Fichiers touchés

| Fichier | Quoi |
|---|---|
| `src/entity_mobs/e2e.rs` | nouveau : le module et ses deux tests (79 `assert*`) |
| `src/entity_mobs/mod.rs` | **une ligne** : `pub mod e2e;` |
| `src/entity_mobs/MANQUANT.md` | section **§12** (M-19, M-20, 3 corrections, 3 non-manques) + correction du `message_id` au §2.3 |
| `RAPPORT_RAIDER_E2E.md` | ce rapport |
