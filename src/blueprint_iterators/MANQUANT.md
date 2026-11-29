# MANQUANT — `src/blueprint_iterators`

Date : 23/11/2026. Ce que les trois parcours porteraient s'ils avaient l'API, avec ce que
chacun coûte. Rien de ce qui suit n'est écrit en code fictif : chaque manque est
contourné par un **fait d'appelant** ou par un **refus nommé**, jamais par une invention.

---

## 1. Savoir si une pile est un tag d'items — pas d'équivalent `item_in_tag`

**Java.** `LoadOnlyStructureHandler.isStackFree` (lignes 65-71) répond sur trois cas, et
le deuxième est un **tag d'items** :

```java
itemStack.isEmpty()
  || itemStack.is(ItemTags.LEAVES)
  || itemStack.getItem() == new ItemStack(ModBlocks.blockDecorationPlaceholder, 1).getItem()
```

**Ce que l'API expose.** Les tags **de blocs** (`crates/horizon-mod-vocab/src/host/tags.rs:21`,
`fn block_in_tag(&self, block: BlockKey, tag: &str) -> Option<bool>`), les tags de
**fluides** (`:40`) et les tags d'entités de **type** (`host/entities.rs:51`,
`entity_type_in_tag`). Aucune méthode ne répond « cet `ItemKey` est-il dans
`minecraft:leaves` ? » — un `grep` sur `host/` ne trouve `item_in_tag` nulle part.

**Ce que le port fait à la place.** `load_only::Stack` est une **classification** que
l'appelant fournit : `Empty`, `Leaves`, `DecorationPlaceholder`, `Material`. La règle
(les trois premiers sont libres) est portée et testée ; le classement ne l'est pas.

**Ce que ça coûte.** Un appelant qui veut la vraie réponse doit interroger le registre
d'items lui-même, ou demander la même chose par nom (`_leaves`) — ce qui est faux pour
`azalea_leaves` comme pour un mod qui ajoute ses propres feuilles. La bonne correction
est une méthode `item_in_tag(item: ItemKey, tag: &str) -> Option<bool>` à côté de
`block_in_tag`, dans `crates/horizon-mod-vocab/src/host/`.

---

## 2. Sept ordres de parcours sur huit

**Java.** `StructureIterators.java:24-34` enregistre huit noms :
`default`, `inwardcircle`, `inwardcircleheight1..4`, `hilbert`, `random`. Un ordre de
travail sauvegarde le sien par **nom** (`getIteratorType`,
`AbstractEntityAIStructureWithWorkOrder.java:247-251`, `EntityAIQuarrier.java:363`,
`:497`), donc un ordre de travail venu d'une sauvegarde peut demander n'importe lequel.

**Ce que le port fait.** `order::Order` ne porte que `default` (le serpentin,
`BlueprintIteratorDefault.java:26-83`). `Order::named` distingue les deux cas de Java :
nom inconnu de la table → `default` (le repli de `:81-84`) ; nom **enregistré** mais non
porté → `Refusal::OrderNotPorted { id }`, bruyant.

**Coût de chaque ordre non porté** (aucun n'est utilisé par les huttes du pack : `default`
est ce que `setIteratorType` écrit par défaut) :

| Nom | Ce qu'il fait | Ce qu'il faudrait porter |
| --- | --- | --- |
| `inwardcircle` | spirale depuis le bord vers le centre | `BlueprintIteratorInwardCircle.java` (≈ 120 lignes) : un état de côté courant, et la même boucle d'arrêt |
| `inwardcircleheight1..4` | la même spirale, `n` couches à la fois | `BlueprintIteratorInwardCircleHeight.java` (≈ 90) : la spirale paramétrée par une hauteur |
| `hilbert` | courbe de Hilbert sur la grille | `BlueprintIteratorHilbert.java` (≈ 150) : la conversion index ↔ (x, z) et sa récursion |
| `random` | tirage pseudo-aléatoire | `BlueprintIteratorRandom.java` (≈ 60) mais avec une **graine** à porter : sans graine, un parcours n'est pas rejouable, et le port ne peut pas le tester (§ « randomness » de `src/ai/mod.rs`) |

Tant que ce n'est pas fait, `Order::named("hilbert")` refuse : c'est bruyant, pas faux.

---

## 3. `IAnchorBlock` est une interface, le port compare un **nom**

**Java.** `Blueprint.findPrimaryBlockOffset` (`Blueprint.java:591-604`) reconnaît une
cellule d'ancre par `blockInfo.getState().getBlock() instanceof IAnchorBlock` — une
interface de marqueur, implémentée par `BlockTagSubstitution` et par rien d'autre dans
Structurize (`blocks/schematic/BlockTagSubstitution.java:19`, vérifié par `grep -rln
IAnchorBlock` : deux fichiers). Un mod tiers peut en implémenter une autre.

**Ce que le port fait.** `frame::ANCHOR_BLOCK = "structurize:blocktagsubstitution"` : le
nom d'enregistrement, mesuré sur le corpus (264 fichiers le posent, et les 264 sont bien
des cellules, pas seulement des entrées de palette). C'est exact pour ce pack et **faux
pour un mod qui ajouterait une seconde ancre**.

**Ce que ça coûterait.** Soit une méthode `block_implements(block: BlockKey, interface:
&str)` dans le vocab (le jeu ne sait pas répondre), soit — plus juste — un **tag de bloc**
`structurize:anchors` que Structurize ne déclare pas. Aucun des deux n'existe : le nom est
le seul fait disponible, et il est documenté comme tel dans `frame::ANCHOR_BLOCK`.

---

## 4. `primary_offset` n'est lu par personne, et le port ne peut pas le corriger

**Java.** `optional_data.structurize.primary_offset` est **écrit** par l'outil de
construction (`BlueprintUtil.java:274-280`) et **jamais lu** au chargement :
`getPrimaryBlockOffset()` ne lit que le scan décrit en §3. Mesuré : 575 fichiers du corpus
ont deux candidates ou plus, dont **261** à cause du bloc d'ancre ; pour eux, la
déclaration désigne une cellule que Java n'utilise pas, et 3 fichiers perdent leurs tags
d'échafaudage (`RAPPORT.md` §1.4).

**Ce que le port fait.** `anchor_of` reproduit le scan, et `AnchorSource` dit d'où vient
la réponse (`Payload`, `AnchorBlock`, `Fallback`) pour qu'un journal puisse expliquer
l'écart. Rien n'est corrigé : ce serait un changement de comportement du jeu, pas un
portage.

**Ce qu'il faudrait décider (hors de ce dossier).** Soit garder le comportement de Java,
soit lire `primary_offset` et changer où les 261 fichiers sont posés — un changement
visible pour un joueur, qui mérite sa propre PR et sa propre mesure. Le port laisse la
déclaration disponible (`Blueprint::primary_offset`) pour que la décision se prenne là où
elle doit se prendre.

---

## 5. `getMaxBlocksCheckedPerCall` vient d'une configuration

**Java.** Deux valeurs selon le handler : `10000` en dur pour un constructeur
(`BuildingStructureHandler.java:300-303`), et
`Structurize.getConfig().getServer().maxOperationsPerTick.get()` pour le handler créatif
(`CreativeStructureHandler.java:70-73`, `:112-115`).

**Ce que le port fait.** `MAX_BLOCKS_CHECKED_PER_CALL = 10_000` pour la constante, et
`LoadOnly::new(..., per_call)` pour l'autre : la valeur est un paramètre, et le test
`the_budget_is_max_plus_one_checks` prouve le **comportement** de la boucle à cette
valeur, pas la valeur.

**Ce qui manque.** Aucune API de configuration dans le vocab. Un mod wasm ne peut pas lire
`maxOperationsPerTick` ; l'appelant (l'IA du constructeur) doit le lui passer.

---

## 6. Le monde : deux branches de `iterateWithCondition` restent à l'appelant

**Java.** `AbstractBlueprintIterator.iterateWithCondition` (lignes 91-119) saute une
cellule pour **deux** raisons : `skipCondition.test(info, worldPos, handler)` (`:105`) et
`IPlacementHandler.doesWorldStateMatchBlueprintState(info, worldPos, handler)` (`:109`),
la seconde appelant `triggerSuccess` avant de continuer.

**Ce que le port fait.** Un seul prédicat `FnMut(Pos) -> bool` sur la position **locale** ;
l'appelant y met les deux questions. Rien n'est perdu, mais rien n'est fourni : la
comparaison d'état et l'écriture dans l'entité de bloc sont des affaires de
`crate::colony_world` et de `crate::placement::decide`.

**Ce qui manque pour les fournir ici.** Rien côté API (`host/block_entities.rs:11`
`block_entity`, `:58` `block_entity_data`, `:126` `block_entity_replace_data` existent) :
c'est une décision de découpage, pas un trou. Elle est écrite ici pour qu'on ne croie pas
que le port a oublié la seconde branche.

---

## 7. Le parcours ne manque pas : c'est `Scene` qui ne porte pas le blueprint

**Voulu (T-0075).** Que l'IA du constructeur appelle `walk` sans recharger le blueprint.

**Ce qui existe ici.** Tout ce qu'il faut pour énumérer : `Advance`, `Step`, `walk`,
`Layer::new`/`set_layer`/`set_progress` (`layer.rs`), et les tags d'un pas `BUILD_FRAME`
(`frame::frames_of`). Rien ne manque dans ce dossier.

**Où est le trou.** Dans l'appelant : `crate::ai::worker::Scene` (`src/ai/worker.rs:513-520`) et
`crate::ai::facts::{WorldFacts, BuilderFacts}` (`src/ai/facts.rs:932-943`, `:782-847`) ne portent
aucun `Blueprint` ; l'unique entrée, `ai::builder::placement_step` (`src/ai/builder.rs:282`), le
reçoit en paramètre. Le symbole exact à ajouter —
`BuilderFacts::blueprint: Option<Arc<crate::blueprint::format::Blueprint>>` — est décrit dans
`src/ai/MANQUANT.md` §9, avec la ligne Java qui tranche entre cadre et couche
(`AbstractEntityAIStructure.java:379-399`).

**Fait à la place.** Aucun parcours inventé : les trois parcours restent ceux de Java, et le
producteur déjà branché (`ai::facts::next_cell`, `src/ai/facts.rs:745-774`) les appelle.

---

## 8. Aucune autre dépendance

Les trois parcours ne lisent **aucun** fichier, n'appellent **aucun** hook, et n'importent
`mod_api` que pour lire un `Compound` déjà parsé (`frame::tags_of`). Il n'y a donc pas de
`Host` à demander pour ce dossier : les huit points ci-dessus sont les seuls, et trois
d'entre eux (§3, §5, §7) ne sont pas des trous d'API mais des faits que seul l'appelant
possède.
