# Ce qui manque à l'API pour exécuter `misc_behaviour`

Trois sujets, cinq trous. Aucun n'est contourné par du code fictif : ce qui suit est
ce que j'ai voulu appeler, la mesure qui prouve que ça n'existe pas, et la primitive
qui fermerait le trou. Les chemins sont relatifs à
`port-minecolonies/.horizon/sdk/` pour le SDK et à
`minecolonies-src/src/main/java/com/minecolonies/` pour le Java.

---

## M-1 — Aucune requête « ce type de dégâts est-il dans ce tag ? », et aucun type
de message de mort

**Ce que je voulais faire.** Remplir [`Blow`](../src/misc_behaviour/death_message.rs)
depuis le coup qui tue un citoyen : `is_fall`, `always_most_significant_fall`,
`kind`, le nom du tueur, le nom de son arme. C'est tout ce que
`CitizenCombatTracker.getDeathMessage` (`core/entity/citizen/CitizenCombatTracker.java:58-119`)
lit.

**Ce qui existe.** Le hook donne déjà la source :
`HurtSource { damage_type: &str, causing: i32, direct: i32, position: [f64; 3] }`
(`crates/horizon-mod-vocab/src/host/living.rs`, porté par
`hooks/living_damage_pre.rs:23-30`), et deux des quatre faits sont lisibles :
`entity_name(entity) -> Option<String>` (`host/entities.rs:144`) pour les noms,
`living_hand_item(living, Hand::Main)` (`host/living.rs:199`) plus
`hover_name(&stack) -> String` (`host/items.rs:151`) pour l'arme.

**Ce qui manque, en trois morceaux.**

1. **La requête de tag.** `DamageTypeTags.IS_FALL` et
   `DamageTypeTags.ALWAYS_MOST_SIGNIFICANT_FALL` sont testés deux fois
   (`CitizenCombatTracker.java:65`) et décident de la moitié des branches.
   `grep -rn "is_fall\|damage_type_tag\|is_projectile" crates/` : **aucun
   résultat**. Le même trou est déjà écrit dans
   [`src/cavalry/MANQUANT.md`](../src/cavalry/MANQUANT.md) §M-4 pour
   `IS_EXPLOSION`/`IS_PROJECTILE` — ce n'est pas une seconde demande, c'est la même
   primitive qui débloque un site de plus.
2. **Le type de message de mort.** `lastSource.type().deathMessageType()`
   (`:58`) n'a aucun équivalent : `HurtSource` porte `damage_type: &str` et rien de
   plus. Le port reçoit donc [`Kind`](../src/misc_behaviour/death_message.rs)
   en fait, et un appelant ne peut pas le calculer.
3. **`hasCustomHoverName()`.** `:74`, `:84` et `:117` testent
   `!stack.isEmpty() && stack.hasCustomHoverName()` — c'est ce qui choisit
   `.item`. `hover_name()` rend **toujours** une chaîne (le nom par défaut quand
   l'objet n'est pas nommé) et aucun composant de nom n'est exposé sur
   `ItemStack` (`crates/horizon-mod-vocab/src/item/item_stack.rs:62-67`, et
   `grep -rn "CustomName" crates/` ne rend rien pour un objet). Utiliser
   `hover_name()` seul ferait dire `death.attack.mob.item` à **chaque** mort par
   un mob tenant une épée nue.

**La primitive qui fermerait les trois.**

```rust
// crates/horizon-mod-vocab/src/host/living.rs (ou entities.rs), en lecture
/// `DamageType.is(TagKey<DamageType>)` : le type `damage_type` appartient-il au tag
/// `tag` (`minecraft:is_fall`, `minecraft:always_most_significant_fall`) ?
/// None sur une poignée périmée ou un identifiant inconnu.
fn damage_type_in_tag(&self, damage_type: &str, tag: &str) -> Option<bool>;

/// `DamageType.deathMessageType()` : `default`, `fall_variants` ou
/// `intentional_game_design` (`DeathMessageType`), None pour un type inconnu.
fn damage_message_type(&self, damage_type: &str) -> Option<DeathMessageTypeKey>;

/// `ItemStack.hasCustomHoverName()` : l'objet porte-t-il un nom qui n'est pas le
/// sien ? None pour une pile vide.
fn item_has_custom_name(&self, stack: &ItemStack) -> Option<bool>;
```

**Ce que le port fait en attendant.** [`Blow`](../src/misc_behaviour/death_message.rs)
prend les faits en arguments. La règle — l'ordre des branches, les trois clés
`death.fell.*`, `equals(null)` qui donne `assist` — est portée et testée sans tag ;
seul le **remplissage** de la structure reste à faire le jour où M-1 sera fermé.

---

## M-2 — Aucun canal de message de colonie, avec priorité et audience

**Ce que je voulais faire.** Envoyer la phrase de mort aux **managers** de la
colonie, en priorité `DANGER` (`EntityCitizen.java:1591-1614`) ; et la phrase d'un
raid pirate aux mêmes (`AbstractShipRaidEvent.java:216-218`).

**Ce qui existe.** Une ligne vers **un** joueur :
`player_tell(player: PlayerRef, line: Text) -> Result<bool, TextFormError>`
(`host/players.rs:655`).

**Ce qui manque.** `MessageUtils.format(...).sendTo(colony).forManagers()` résout
l'audience (les managers de cette colonie) et porte une priorité
(`MessagePriority.DANGER`) que le client affiche autrement. Le SDK n'a ni l'un ni
l'autre : un appelant doit résoudre lui-même la liste des managers et envoyer N
lignes, et la priorité se perd.

**La primitive.**

```rust
/// `MessageUtils.format(line).withPriority(p).sendTo(colony).forManagers()`, la
/// moitié serveur : la colonie reçoit la ligne, l'audience et la priorité sont
/// déclarées, `true` si au moins un joueur l'a reçue.
fn colony_tell(&mut self, colony: ColonyRef, line: Text, audience: MessageAudience,
               priority: MessagePriority) -> bool;
```

**Ce que le port fait.** `Line::to_text()` rend la composante exacte
(`Text::translate`, clé non résolue, lien cliquable et survolé compris — voir
`crates/horizon-mod-vocab/src/text/mod.rs:220-270`) ; l'envoi et l'audience sont
l'affaire de l'appelant.

---

## M-3 — Dessiner la boîte : pas de profondeur `GREATER`, pas de largeur en blocs,
pas de texte dans le monde

Trois écarts indépendants, tous sur [`TimedBox::segments`](../src/misc_behaviour/timed_box.rs).

**(a) La passe fantôme.** Java dessine la boîte **deux fois** : une passe
`LINES_INSIDE_BLOCKS` dont le test de profondeur est `GL_GREATER`
(`core/client/render/worldevent/RenderTypes.java:40-41`, `:101`) — elle ne se voit
que là où un bloc la recouvre, c'est le fantôme à travers les murs — puis une passe
`LINES_OUTSIDE_BLOCKS` en `LEQUAL` (`:81`). Le SDK n'a que
`WorldDepth::{Tested, ThroughWalls}` (`crates/horizon-mod-vocab/src/client/world_draw.rs:3-12`) :
`Tested` approxime la seconde, **aucune** n'exprime `GREATER`.

```rust
// crates/horizon-mod-vocab/src/client/world_draw.rs
pub enum WorldDepth { Tested, ThroughWalls, Greater }  // `GL_GREATER`, sans écriture
```

**(b) La largeur du trait.** Java épaissit l'AABB d'une demi-largeur de `0.025`
**en blocs** (`TimedBoxRenderData.java:52`, appliqué par
`ColonyWorldRenderMacros.java:24-57`) ; `WorldLine::width` est en **pixels**
(`client/world_draw.rs:14`, `:25`), et convertir l'un en l'autre demande la
projection de l'image, qu'aucune API n'expose.

```rust
// client/world_draw.rs : une largeur dans l'unité de l'auteur de la géométrie
pub width_in_blocks: Option<f32>,   // None = `width` en pixels
```

**(c) Le texte de la boîte.** `TimedBoxRenderData.render` écrit ses textes avec
`WorldRenderMacros.renderDebugText` (`:55`) : police, orientation caméra, trois
chaînes par ligne, coupure à `8 * 8 * 16` blocs carrés. Le contexte de dessin du SDK
n'a **que** des lignes et des quads (`client/world_draw.rs:14-65`) : aucun texte dans
le monde. [`TimedBox::rows`](../src/misc_behaviour/timed_box.rs) porte le
groupement et la distance ; le dessin n'existe pas.

```rust
// ClientWorldDrawContext, à côté de `lines` et `quads`
/// Des lignes de texte dans l'espace du monde, centrées sur `at`, empilées vers le
/// haut, dessinées face à la caméra.
fn text(&mut self, at: [f64; 3], lines: &[String], colour: u32, depth: WorldDepth)
    -> Result<(), DrawError>;
```

**Et une note qui n'est pas un trou.** Les hooks existent
(`hooks/submit_custom_geometry.rs`, `hooks/render_level_stage.rs`) mais
`src/lib.rs` n'en souscrit aucun : la géométrie de la boîte est calculée et
personne ne la dessine. C'est le même constat que
[`src/manager_01/MANQUANT.md`](../src/manager_01/MANQUANT.md) §2, qui l'a écrit
pour `Highlights::frame` ; souscrire `submit_custom_geometry` est une ligne dans
`lib.rs`, donc une décision d'orchestrateur, pas une API manquante.

---

## M-4 — Un blueprint de navire n'est pas un modèle de structure

**Ce que je voulais faire.** Vérifier que le navire que la taille désigne existe,
avant de le faire placer : `StructurePacks.getBlueprint(STORAGE_STYLE,
"decorations/ships/small_pirate_ship.blueprint")`
(`core/colony/events/raid/pirateEvent/ShipBasedRaiderUtils.java:136-140`) puis
`blueprint.setRotationMirror(...)` (`AbstractShipRaidEvent.java:185-186`).

**Ce qui existe.** `structure_template(id, at, rotation, mirror) ->
Option<StructureTemplateSnapshot>` (`host/world_edit.rs:86-105`) : un **modèle de
structure vanilla** (`StructureTemplateManager`, NBT), placé virtuellement.

**Ce qui manque.** Un `.blueprint` de Structurize vit dans un **pack** de
structures, pas dans les modèles de structure du jeu : pas de lookup par couple
`(pack, chemin)`, pas de rotation miroir sur un blueprint. Java ne vérifie d'ailleurs
rien — si le fichier manque, `getBlueprint` rend `null` et la ligne suivante lève
une `NullPointerException` ; le port, lui, ne peut même pas le constater.

**La primitive.**

```rust
/// `StructurePacks.getBlueprint(pack, path)` sans le charger : le pack `pack`
/// contient-il `path` ? None pour un pack inconnu ou un chemin qui sort du pack.
fn structure_pack_has(&self, pack: &str, path: &str) -> Option<bool>;
```

**Ce que le port fait.** [`ShipSize::blueprint_path`](../src/misc_behaviour/ship_size.rs)
construit le chemin exact, deux fois (`.../ships/small_pirate_ship.blueprint`, et
l'épave) ; la vérification de son existence est nommée ici plutôt qu'inventée.

---

## M-5 — Un texte de boîte ne se résout qu'auprès d'un client

**Ce que je voulais faire.** Écrire dans la boîte la phrase d'une faute de
placement, comme Java : `Component.translatable(key).getString()`
(`core/client/gui/WindowSupplies.java:189`).

**Ce qu'il faut savoir.** La résolution existe mais côté client seulement :
`ConfigClientHost::translate(&self, key: &str) -> Option<String>`
(`host/config.rs:201-203`, accès `ClientSetup`). C'est suffisant pour une boîte
(elle est créée dans une fenêtre client) et c'est pourquoi
[`fault_box`](../src/misc_behaviour/timed_box.rs) range **la clé** : l'appelant
qui a un `ClientHost` la résout avant de dessiner, comme `WindowSupplies` le fait.

**Ce qui manque vraiment.** Rien pour la boîte elle-même ; la ligne est écrite ici
pour qu'on ne cherche pas un `translate` serveur qui n'existe pas — et pour dire
que `DeathMessage.line.to_text()`, lui, garde volontairement la clé non résolue :
Java envoie aussi une composante, pas une chaîne.
