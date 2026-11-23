# Audit de fidélité — `expedition_log.rs` contre `ExpeditionLog.java`

Relecture de fidélité de **`src/colony_buildings/expedition_log.rs`** (1 946 l.
avant cet audit, 2 031 après les commentaires ajoutés) contre
`core/colony/buildings/modules/expedition/ExpeditionLog.java` (402 l.), ses
dépendances de sémantique (`api/crafting/ItemStorage.java`,
`api/util/ItemStackUtils.java`, `core/colony/crafting/ItemStorageFactory.java`,
`api/colony/requestsystem/StandardFactoryController.java`,
`api/util/constant/SerializationIdentifierConstants.java`) et le seul écrivain
(`core/entity/ai/workers/production/EntityAIWorkNether.java`).

Méthode, pour chaque règle : le commentaire `fichier.java:ligne` du Rust est
ouvert, **le Java est relu à cette ligne d'abord**, la règle en est redérivée,
puis comparée au code Rust. Aucune correction n'a été faite sans une ligne Java
qui la contredit ou la confirme.

Pas de compilation lancée (consigne de la mission) : ce rapport porte sur la
lecture, pas sur un build. Le seul changement de code est
`Refusal::is_the_ports_own` — un prédicat qui **décrit** Java, il ne lit ni
n'écrit rien — plus un test qui le tient ; le reste est de la documentation de
règle (cinq paragraphes neufs et les citations rectifiées du §4).

## 0. Verdicts

| Verdict | Sens |
| --- | --- |
| **fidel** | même condition, même valeur, même format |
| **fidel (refus du port)** | le port refuse là où Java répond un défaut ; le refus est nommé et documenté comme sien |
| **partiel** | une partie de l'entrée de la règle manque au port, et c'est écrit |
| **divergent → corrigé** | le Rust disait autre chose que le Java ; aligné ici |

## 1. Les règles, une par une

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 1 | `Status` (six constantes, ordre de déclaration) | `ExpeditionLog.java:41-49` | fidel |
| 2 | `StatType` (deux, et le commentaire `:51-53` qui interdit un troisième) | `:51-58` | fidel |
| 3 | `ExpeditionLog` (sept champs + défauts) | `:60-66` | fidel |
| 4 | `new` / `Default` (`NONE`, 0, `None`, vides) | `:60-66` | fidel |
| 5 | `reset` (sept remises, rien d'autre) | `:73-82` | fidel |
| 6 | `status` / `set_status` (aucune table de transitions) | `:88-100` | fidel |
| 7 | `id` (id **d'entité**, 0 = personne) | `:106-109`, `:145`, `:157` | fidel |
| 8 | `name` (nullable, **pas** remis à zéro par `setKilled`) | `:113`, `:116-119` | fidel |
| 9 | `stat` (`getOrDefault(stat, 0.0)`) | `:126-129` | fidel |
| 10 | `set_citizen(Some)` (id, nom, **deux** stats, écrasées) | `:145-148` | fidel |
| 11 | `set_citizen(None)` (trois champs seulement) | `:137-142` | fidel |
| 12 | `set_killed` (id → 0, statut `KILLED`, nom et stats gardés) | `:155-159` | fidel |
| 13 | `equipment` (liste de **slots**, vides compris) | `:163-168` | fidel |
| 14 | `set_equipment` (copie, pas d'aliasing) | `:176-181` | fidel |
| 15 | `mobs` (tri décroissant sur le compte) | `:188-194` | fidel |
| 16 | `add_mob` (`merge(mobType, 1, Integer::sum)`) | `:200-203` | fidel |
| 17 | `loot` (tri décroissant sur le montant) | `:209-214` | fidel |
| 18 | `add_loot` (accumulation par objet, taille de pile ignorée) | `:220-231` | **partiel** — §3.1 (clés NBT filtrées) |
| 19 | `to_tag` (mêmes sept clés, mêmes noms) | `:237-273`, `:31-39` | fidel |
| 20 | stats du fichier = **seulement** celles capturées, clés `health`/`saturation` | `:243-248` | fidel |
| 21 | `equip` = un `ItemStack.save` par slot, `{}` si vide | `:250-255` | fidel (vanilla non lisible ici, §5) |
| 22 | `mobs` = un `{type, count}` par type | `:257-265`, `:261-262` | fidel |
| 23 | `loot` = un enregistrement `StandardFactoryController` (`NType` 27 + `Data`) | `:267-272`, `:270` | fidel |
| 24 | `from_tag` statut (`Enums.getIfPresent(...).or(NONE)`) | `:281` | **fidel (refus du port)** — §3.2 |
| 25 | `id` puis `name` (`""` → `None`) | `:282-284` | fidel |
| 26 | stats relues par `StatType.values()` + `contains(key)` | `:286-295` | fidel |
| 27 | équipement relu par `ItemStack.of` | `:297-302` | fidel (refus du port sur l'id) — §3.4 |
| 28 | mobs relus par **`put`** (pas `merge`), type inconnu sauté | `:304-315`, `:309`, `:311-314` | fidel (registre manquant, §3.4) |
| 29 | loot relu par **`put`** (pas merge) | `:317-323`, `:322` | fidel (refus du port sur `stack` absent, §3.3) |
| 30 | `to_compound` (mêmes champs, un `Compound` au lieu du buffer) | `:330-359` | fidel (deux écarts écrits) — §3.6 |
| 31 | `from_compound` (tous les champs requis) | `:365-401` | fidel (idem) |
| 32 | `MODULE` / `key.rs` / `gate` (clé `netherworker_expedition`, porte de recherche) | `BuildingModules.java:631`, `ExpeditionLogModule.java:17`, `:46-52` | fidel |
| 33 | `same_loot` (`ItemStorage.equals`) | `ItemStorage.java:255-273` + `ItemStackUtils.java:561-604` | **partiel** — §3.1 |
| 34 | `put_loot` (une ligne remplace, elle n'ajoute pas) | `:322`, `:399` | fidel, nuance écrite — §3.5 |
| 35 | `Refusal` (7 variantes) et `is_the_ports_own` | `:281`, `:309`, `:284-287`, `:291-294` | **divergent → corrigé** — §2.1 |

## 2. Divergence corrigée dans le code

### 2.1 `Refusal::is_the_ports_own` mentait sur `UnknownLootType`

La fonction sert à distinguer un refus qui **remplace un défaut de Java** d'un
refus qui **double un échec de Java**. Elle répondait `true` pour
`UnknownLootType`, quelle que soit la payload.

Le Java, lui, dépend de la payload :

- `StandardFactoryController.java:277-287` — `NType` **présent** : `getShort` puis
  `getFactoryForOutput(classId)`, qui **lève** `IllegalArgumentException` quand
  l'id n'est celui d'aucune fabrique, et la relance enveloppée (`:284-287`). Le
  chargement échoue : ce n'est pas la règle du port.
- `:289-300` — `NType` **absent** : repli sur le nom de classe (`NBT_TYPE`), donc
  une vieille sauvegarde **se lit**. Refuser est alors un choix du port
  (`MANQUANT.md` §10.6).

Avant :

```rust
pub fn is_the_ports_own(&self) -> bool {
    match self {
        Refusal::UnparsableName { key, .. } => *key != TAG_MOBS,
        _ => true,
    }
}
```

Après :

```rust
pub fn is_the_ports_own(&self) -> bool {
    match self {
        Refusal::UnparsableName { key, .. } => *key != TAG_MOBS,
        Refusal::UnknownLootType { id } => id.is_none(),
        _ => true,
    }
}
```

Le cas que le port ne peut pas trancher est écrit sur la méthode : un id qui
nomme une **autre fabrique enregistrée** (`IMMUTABLE_ITEM_STORAGE_ID` = `45`,
`SerializationIdentifierConstants.java:53`) se désérialise chez Java et pas ici.
Sans registre des fabriques, `Some(_)` est donc déclaré comme l'échec de Java —
le cas courant. Un test neuf (`a_refusal_java_would_have_failed_on_is_not_the_ports_own`)
tient les trois branches, et la phrase « four of the seven are the port's own »
de l'en-tête du type, fausse, est remplacée par la règle exacte.

## 3. Divergences de comportement constatées — et ce qu'il en est fait

### 3.1 L'égalité des clés de butin n'est **pas** `ItemStorage.equals` complet

`ItemStorage.equals` (`api/crafting/ItemStorage.java:255-273`) délègue à
`ItemStackUtils.compareItemStacksIgnoreStackSize(that, this, true, true)` ;
`same_loot` compare `item` et le patch de composants. Ça coïncide **sauf** sur
deux points, tous deux dans `ItemStackUtils.java` :

1. **`CHECKED_NBT_KEYS`** (`:141`) : pour un objet enregistré dans cette table
   (remplie par un data pack, `core/datalistener/ItemNbtListener.java:53-73`,
   synchronisée par `CompatibilityManager.java:210-263`), la comparaison ne
   regarde **que les clés listées** (`:574-604`). Deux piles qui ne diffèrent que
   d'une autre clé NBT sont donc égales en Java, et différentes ici. Conséquence
   observable : `addLoot` fusionne en **une** ligne ce que le port garde en
   **deux**. L'inverse ne se produit jamais.
2. `if (isEmpty(a) && isEmpty(b)) return true` (`:551-554`) : deux piles vides sont
   égales quel que soit l'id d'objet. `air × 0` et `stone × 0` font une seule ligne
   en Java, deux ici — mais `add_loot` n'entre jamais de pile vide, donc seule une
   sauvegarde retouchée y arrive.

**Non corrigeable ici** : le port n'a ni registre d'objets ni data pack, donc il ne
peut pas savoir quels objets sont enregistrés, encore moins leurs jeux de clés.
C'est écrit sur `same_loot`, avec la ligne Java ; c'est une entrée de plus pour le
`MANQUANT.md` §10.5 (un module de comparaison commun, nourri par l'hôte).

### 3.2 Statut inconnu : le port refuse, Java répond `NONE`

`:281` `Enums.getIfPresent(Status.class, ...).or(Status.NONE)`. Le port rend
`Refusal::UnknownStatus` et n'ouvre pas le journal. C'est un choix déjà documenté
(perte silencieuse contre refus nommé), il n'est pas modifié — mais il vaut d'être
noté que **la chaîne vide** tombe dans ce refus (`Status::parse("")` → `None`)
alors que Java lit `NONE`, et qu'aucun test ne pinçait ce cas précis.

### 3.3 Une ligne de butin sans `stack` : refus, là où Java fabrique une ligne d'air

`ItemStorageFactory.java:79` lit `nbt.getCompound(TAG_STACK)` : clé absente →
compound vide → `ItemStack.of` → `EMPTY` → Java range une ligne **air** avec le
montant de l'enregistrement. Le port rend `Refusal::WrongKind`. Divergence
assumée et maintenant écrite sur `loot_of_record`, pour la même raison que
`add_loot` refuse de créer une pile vide : une ligne « air × N » n'est un butin
pour personne, et c'est le seul chemin qui en fabriquerait une.

### 3.4 Id d'objet inconnu du registre

Même compromis que les mobs (`MANQUANT.md` §10.3) : `ItemStack.of` répond `EMPTY`
pour un id qui n'est pas un objet enregistré, le port le garde puisqu'il n'a pas de
registre. C'est dit sur `stack_of_tag`. Seul le nom **inanalysable** est refusé, ce qui
est bien le comportement de Java (`ItemStack.of` attrape et rend `EMPTY`, `:309`
lève pour un mob).

### 3.5 `put_loot` sur une ligne écrite deux fois

`HashMap.put` garde l'**ancienne clé** et ne remplace que la valeur ; `getLoot()`
trie le `keySet` (`:211-213`), donc un serveur Java afficherait le montant de la
**première** ligne, alors que le port remplace la ligne entière (montant de la
seconde). Le cas ne peut pas venir de l'écrivain Java (`serializeNBT` itère la map,
`:267-272`). Écrit sur `put_loot` et dans `MANQUANT.md` §10.6 ; non modifié, la
distinction clé/valeur n'existant pas dans un `Loot`.

### 3.6 Le format réseau n'est pas celui du buffer

`:330-401` sérialise dans un `FriendlyByteBuf` : `ordinal()` pour l'état
(`:332`/`:367`), `writeItem` pour un slot (`:344`), `writeRegistryIdUnsafe` pour un
mob (`:350`/`:387`), `writeShort` + `writeItem` + `writeVarInt` +
deux `writeBoolean` pour une ligne de butin (`StandardFactoryController.java:318`,
`ItemStorageFactory.java:88-94`). Le port écrit un `Compound` (convention du
dépôt, `network/common.rs:15-19`), avec l'état en **nom**, le mob en **nom de
registre** et les enregistrements au format **fichier**. Les trois écarts sont
écrits (en-tête du fichier, `to_compound`, `MANQUANT.md` §10.4) ; ils sont
volontaires et cohérents : un `Compound` est relisible par un humain, un ordinal
non.

### 3.7 L'enveloppe `expedition` du module

`ExpeditionLogModule.java:42` : `compound.contains(TAG_LOG) ? getCompound(TAG_LOG)
: compound` — une sauvegarde ancienne range le journal sous `expedition` et le
module accepte encore la forme plate. `expedition_log.rs` ne modélise que la
forme plate (c'est `ExpeditionLog.deserializeNBT`, pas le module). Un lecteur qui
brancherait `from_tag` sur le compound d'un module ancien lirait donc un journal
**vide** sans erreur. Hors périmètre de ce fichier, à savoir pour la couche qui
lira les sauvegardes.

## 4. Citations Java corrigées

Toutes vérifiées en ouvrant le fichier à la ligne. Aucune autre ligne citée par
`expedition_log.rs` n'a été trouvée fausse : `:31-39`, `:41-49`, `:51-58`,
`:60-66`, `:73-82`, `:88-100`, `:106-109`, `:113`, `:116-119`, `:126-129`,
`:135-150`, `:155-159`, `:163-181`, `:188-194`, `:200-203`, `:209-214`,
`:220-231`, `:237-273`, `:279-324`, `:309`, `:311-314`, `:330-359`, `:365-401`,
`EntityAIWorkNether.java:331-334`, `:350`, `:476-499`, `:572`, `:593`,
`ExpeditionLogModuleWindow.java:62-85`, `:68`, `:84-85`,
`BuildingModules.java:630-631`, `ExpeditionLogModule.java:17`, `:46-52`,
`SerializationIdentifierConstants.java:35` sont justes.

| Où | Avant | Après | Preuve |
| --- | --- | --- | --- |
| `LOOT_SIZE` | `ItemStorageFactory.java:30` | `:23` | `TAG_SIZE` est déclaré ligne 23 |
| `LOOT_IGNORE_DAMAGE` | `:35` | `:38` | déclaré ligne 38 |
| `LOOT_IGNORE_NBT` | `:32` | `:33` | déclaré ligne 33 |
| `ITEM_STORAGE_FACTORY` | `getSerializationId` `:100-104` | `:106-110` | méthode lignes 106-110 |
| `FACTORY_DATA` | `StandardFactoryController.java:29` | `:30` | `NBT_DATA` ligne 30 (`NBT_TYPE` est la 29) |
| `Loot` (doc) | `ItemStorage.java:260-266`, `:250-254` | `:255-273`, `:247-253` | `equals` 255-273, `hashCode` 247-253 |
| `Loot` (doc) | `ItemStorageFactory.java:78-80` | `:79-81` | `getCompound`/`setCount(1)`/`getInt` lignes 79-81 |
| `loot_record` | `ItemStorage.java:113-118` | `:117-123` | le ctor `ItemStorage(stack)` est lignes 117-123 |
| `UnknownLootType` | `StandardFactoryController.java:284-289`, `:266-267` | `:291-294`, `:267` | le repli `Type` est 289-300, le `putShort` ligne 267 |
| `Status::Killed` | `EntityAIWorkNether.java:481` | `:481-483` | test ligne 481, `setKilled()` ligne 483 |
| `same_loot` | (absente) | `ItemStackUtils.java:561`, `:574-604` | comparaison id+damage 561, tag 574-604 |

## 5. Ce que je n'ai pas pu vérifier

1. **`item/ItemStack.java` n'existe nulle part ici.** Il n'est ni dans
   `minecolonies-src`, ni dans ce conteneur (aucune source décompilée, aucun jar
   accessible). Trois affirmations du Rust reposent donc sur une prémisse non
   vérifiable ici, et sont maintenant marquées comme telles dans le fichier :
   - `Count` est écrit en **byte** (`MAX_EQUIPMENT_COUNT` = 127, sinon il faudrait
     `putInt` et le plafond serait inventé) ;
   - une pile vide s'écrit `{}` et non `{"id":"minecraft:air"}` ;
   - un `Count` absent se lit **1** et non 0.
   Aucune ne peut changer un comportement de `ExpeditionLog.java` : Java relit par
   `ItemStack.of` dans les deux sens, et le jeu ne produit jamais une pile de 128.
2. **Le contenu de `CHECKED_NBT_KEYS`** vient d'un data pack absent du dépôt
   (`ItemNbtListener.java:53-73`) : impossible de dire quels objets, donc quelle
   part de `add_loot` diverge réellement (§3.1).
3. **Le registre des fabriques** : je ne peux pas savoir si un `NType` autre que
   27 (`45`, `ImmutableItemStorage`, `SerializationIdentifierConstants.java:53`)
   apparaît un jour dans un journal — donc la fréquence du cas aveugle de §2.1.
4. **Aucune compilation lancée**, par consigne : le prédicat modifié
   (`is_the_ports_own`) et le test ajouté sont relus, pas compilés.
5. `AbstractEntityCitizen` **ne redéfinit pas** `getId()` (vérifié par recherche
   dans `api/entity/` et `core/entity/`), donc la prémisse « `id` est un id
   d'entité » tient — mais `Entity.getId()` lui-même est du vanilla, non lisible
   ici.

## 6. Fausses prémisses de la mission

1. **`ExpeditionLogEntry` n'existe pas.** Recherche sur tout `minecolonies-src` :
   aucune occurrence, et le paquet `.../modules/expedition/` ne contient que
   `ExpeditionLog.java`. Le journal n'a pas de type d'entrée : il garde des
   `ItemStorage` dans une `Map<ItemStorage, ItemStorage>` (`:66`) et un
   `List<Tuple<EntityType<?>, Integer>>` (`:188-194`). La sémantique des lignes
   est donc fixée par `ItemStorage` + `ItemStorageFactory`, pas par une classe
   d'entrée — c'est ce que §1 et §3 auditent.
2. **« Le format de fichier » n'est pas un format du journal** : `serializeNBT`
   écrit sept clés dans le compound qu'on lui passe, sans enveloppe
   (`:237-273`), et c'est `ExpeditionLogModule.serializeNBT` (`:36`) qui passe le
   compound du module. La forme `{expedition: {...}}` que certains lecteurs
   imaginent n'est qu'un cas de **relecture** toléré (`ExpeditionLogModule.java:42`,
   §3.7).
3. **Rien de neuf n'est porté** : aucun module, aucune clé, aucune ligne
   `pub mod` n'a été touchée. Le seul fichier de code modifié est
   `expedition_log.rs`, plus ce rapport.
