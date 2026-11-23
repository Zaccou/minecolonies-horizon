# `compat_journeymap` — ce qui manque, avec la recherche faite

Chaque entrée : ce que l'intégration appelle (`fichier.java:ligne`), la primitive Horizon qui le
couvrirait — ou la preuve qu'aucune ne le couvre — et ce que le port fait à la place. Aucune de ces
fonctions n'est écrite en code fictif : ce qui est calculable est dans le module, ce qui ne l'est pas
est ici.

## La recherche, refaite pour ce module

**Elle corrige la prémisse du brief, qui était partiellement fausse.** Le brief annonce « aucune
dépendance à JourneyMap n'est disponible dans le SDK » : vrai, mais il enchaîne sur « aucune primitive
de carte », qui est **faux tel quel**. Ce que le SDK contient réellement :

```sh
cd .horizon/sdk/api/crates
for w in polygon overlay waypoint minimap radar info_slot hud decoration; do
  find . -name '*.rs' -print0 | xargs -0 grep -li "$w" | wc -l
done
# polygon 3 · overlay 49 · waypoint 6 · minimap 10 · radar 0 · info_slot 0 · hud 41 · decoration 31
```

Les quatre résultats qui tranchent, lus un par un :

| Mot | Ce qu'il est vraiment |
| --- | --- |
| `minimap` | un **hook** `Hooks::minimap()` (`hooks/minimap.rs:7-12`, `contract = "replace"`, « the minimap a native mod shows: set `minimap` when it is none yet ») et la structure qu'il prend, `client::Minimap` (`client/types.rs:820-833` : coin, taille, blocs par pixel, rotation, rond/carré). C'est **remplacer la minimap**, pas dessiner dessus. |
| `waypoint` | le style de barre de localisation d'une **entité vivante** : `living_set_waypoint_style(living, style)` (`host/living.rs:667-676`, un `waypoint_style` asset). Aucun point nommé à une position de bloc. |
| `overlay` / `hud` / `decoration` | des couches de rendu (`render_gui_post`, `gui_layer_*`) et les `MapDecorationType` des **cartes d'objet vanilla** — pas une surface de carte de mod. |
| `polygon` / `radar` / `info_slot` | nulle part comme notion de carte (les 3 occurrences de `polygon` sont des couches de modèle 3D). |

**La bonne formulation :** Horizon a des **primitives de dessin** (`Draw::quad`, `Draw::fill`,
`Draw::text`, `gui_paint`, `host/draw.rs:39-83`) et **deux points d'accroche** (`minimap` pour
remplacer la minimap, `render_gui_post` pour dessiner un HUD après elle), mais **aucune surface de
carte** : ni carte plein écran, ni stock de waypoints, ni `DisplayType` / `playerAccepts`, ni dossier
de données par mod. Un port peut donc *devenir* une carte ; il ne peut pas *peindre sur* celle d'un
tiers.

---

## 1. `IClientAPI.show` / `remove` / `removeAll` — le dépôt d'un overlay

**Appelé** : `getApi().show(displayable)` (`Journeymap.java:80-90`), `remove(overlay)`
(`ColonyBorderMapping.java:470`), `removeAll(MOD_ID)` (`EventListener.java:58`).

**Signature dont le port aurait besoin** :

```java
void show(Displayable displayable);          // Journeymap.java:84
void remove(Displayable overlay);            // ColonyBorderMapping.java:470
void removeAll(String modId);                // EventListener.java:58
```

**Réalité** : aucun registre d'overlays nommés dans le SDK. Le plus proche est `Draw`, qui dessine
dans la frame en cours et ne retient rien d'une frame à l'autre : il n'y a pas d'objet à ajouter ni à
retirer. **Conséquence** : `Session::mapping_stopped` rend la liste des overlays à retirer
(`Stopped.records`) au lieu de les retirer, et `Session::logged_out` rend le nombre de waypoints
oubliés — le port dit *ce qu'il faut retirer*, il ne peut pas le faire.

---

## 2. `PolygonHelper.createChunksPolygon(Set<ChunkPos>, int)` — la seule géométrie qui manque

**Appelé** : `PolygonHelper.createChunksPolygon(this.chunks, 256)` (`ColonyBorderMapping.java:398`)
et `(this.loadedChunks, 258)` (`:438`).

**Signature** :

```java
static List<MapPolygonWithHoles> createChunksPolygon(Set<ChunkPos> chunks, int groupSize);
```

**Réalité** : rien. Ni Horizon ni la crate de ce port n'ont de « ensemble de chunks → polygones
simples avec trous ». C'est **la seule géométrie du module qui reste à écrire**, et elle est écrite
nulle part ici : [`overlay::plan`](../src/compat_journeymap/overlay.rs) prend le **nombre** de
polygones en paramètre et dit pourquoi (Java crée le même bloc d'overlay une fois par polygone,
`:401`, `:441`).

**Ce que le port fait, et ne fait pas** : il décrit exactement ce que chaque polygone produit (bande,
surface, forme, étiquette, `activeUIs`) et refuse de deviner le découpage. Un port qui voudrait
peindre devrait écrire ce helper — les 9 515 blueprints du dépôt ont déjà l'outillage de contours
(`port-blueprint`), mais aucune règle de ce module n'en dépend.

---

## 3. `PolygonOverlay` et ses propriétés — le style d'un polygone

**Appelé** : `new PolygonOverlay(MOD_ID, dimension, shape, polygon)` (`:409`, `:424`, `:449`),
`setOverlayGroupName` (`:410`), `setActiveUIs(Context.UI.Fullscreen, Context.UI.Webmap)` (`:411`),
`setTextProperties(this.text)` (`:412`), `setLabel(colonyName)` (`:413`), et les constructeurs
`ShapeProperties` (`:262-273`) et `TextProperties` (`:275-283`).

**Réalité** : aucun type d'overlay. Les valeurs sont portées comme des données
([`overlay::Overlay`], [`overlay::Shape`], [`overlay::Surface`], [`overlay::Band`]) avec les
constantes de style de Java (`CLAIM_STROKE_WIDTH` 4, `LOADED_STROKE_WIDTH` 2, `TEXT_MAX_ZOOM` 2,
`TEXT_SCALE` 2, `TEXT_BACKGROUND` `0x000022`, la bascule `0xDDDDDD` sur un noir de colonie).

**Ce qui manque au port pour peindre** : un `gui_paint` par polygone. `Draw::quad([[f32;2];4], argb)`
(`host/draw.rs:39`) dessine un quadrilatère ; un polygone à trous en demande un par anneau, et
`ShapeProperties.setFillOpacity(.2f)` n'a pas d'équivalent (l'alpha du `argb` de `quad` le fait).
C'est faisable, ce n'est pas fait.

---

## 4. `WaypointFactory.createWaypoint(...)` et le stock de waypoints

**Appelé** : `WaypointFactory.createWaypoint(MOD_ID, pos, label, dimension, false)` (`:179`),
`setIconIdentifier` (`:180`), `setIconTextureSize(16, 16)` (`:181`), `setColor(0x888888)` (`:182`),
`addWaypoint` (`:183`), `removeWaypoint` (`:65`, `:98`, `:136`).

**Signature** :

```java
static Waypoint createWaypoint(String modId, BlockPos pos, String name, ResourceKey<Level> dim, boolean persistent);
void addWaypoint(String modId, Waypoint waypoint);
void removeWaypoint(String modId, Waypoint waypoint);
```

**Réalité** : `living_set_waypoint_style` (`host/living.rs:667-676`) est le seul « waypoint » du SDK,
et il parle du marqueur de barre de localisation **d'une entité** : une position de bloc n'y entre pas.
Il n'existe aucun stock de points nommés, donc **rien à ajouter ni à retirer**.

**Conséquence** : la décision est portée ([`deathpoints::waypoint`] rend un `Deathpoint` avec son
étiquette et ses deux clés de traduction ; `Deathpoints` de
`crate::compatibility::markers` garde le cache), et le point 5 ci-dessous dit ce que la *persistance*
fait défaut.

---

## 5. `IClientAPI.getDataPath(modId)` — le `border.json` par dimension

**Appelé** : `jmap.getDataPath(MOD_ID).toPath().resolve(dimension.location().getPath())`
(`Journeymap.java:98-102`) puis `.resolve("border.json")` (`ColonyBorderMapping.java:76`, `:102`).

**Réalité** : couvert, autrement. `Host::data_files() -> &'static dyn ConfigFiles`
(`host/config.rs:57`) donne une racine par mod, et `ServerHost::world_data_files()`
(`:180`) la racine de la sauvegarde. Le dossier **par dimension** de JourneyMap, lui, n'existe pas :
c'est au port de le composer (`<data_files>/minecolonies/<dimension>/border.json`).

**Ce que le port fait** : [`session::decode`] lit un enregistrement déjà décodé
([`session::RawBorder`]) et applique les cinq `optionalFieldOf` du codec avec un refus nommé
(`MissingDimension`, `MissingId`) — jamais un `unwrap`. Il n'écrit pas de JSON : la crate n'a pas de
codec (`Cargo.toml`, une seule dépendance).

---

## 6. `IClientAPI.playerAccepts(modId, DisplayType)` — la porte par joueur

**Appelé** : `playerAccepts(MOD_ID, DisplayType.Polygon)` (`ColonyBorderMapping.java:394`, `:434`)
et, en v5 seulement, `DisplayType.Waypoint` (`v5/ColonyDeathpoints.java:173`).

**Réalité** : rien. C'est la réponse « ce joueur a-t-il activé l'affichage de ce type ? », un réglage
**dans** JourneyMap. Le port la porte comme un paramètre : `Session::scan` prend le monde, et
[`overlay::Tracker::built`] n'est appelé que si l'appelant a pu dessiner — c'est pourquoi `dirty`
survit à un refus (`:396`). Un port qui peindrait lui-même n'aurait pas besoin de cette porte : il
serait la carte.

---

## 7. Les quatre événements JourneyMap et la décoration du radar

**Appelé** : `ClientEventRegistry.MAPPING_EVENT` (`JourneymapPlugin.java:48`),
`OPTIONS_REGISTRY_EVENT` (`:49`), `INFO_SLOT_REGISTRY_EVENT` (`:50`),
`ENTITY_RADAR_UPDATE_EVENT` (`:51`), et les mutateurs de `WrappedEntity` : `setDisable`
(`:99`, `:115`, `:153`), `setEntityToolTips` (`:129`), `setCustomName` (`:141`), `setColor`
(`:144`, `:157`).

**Réalité** : le « radar » est le nom JourneyMap du nuage de points d'entités dessiné sur sa carte.
Horizon n'a pas de radar (0 occurrence). Les trois premiers événements ont des équivalents de
**cycle de vie** côté client (connexion, changement de dimension, tick), mais aucun n'est un événement
de *carte* : `MAPPING_STARTED` veut dire « JourneyMap commence à cartographier cette dimension », ce
qui n'existe pas ici.

**Ce que le port fait** : [`session`] nomme les six entrées (`mapping_started`, `mapping_stopped`,
`logged_out`, `chunk_loaded`, `scan`, `pending`) et l'appelant les branche sur les événements qu'il a.
La décision du radar elle-même est déjà dans `crate::compatibility::markers::radar` et n'est pas
redite ici.

---

## 8. `OptionCategory` / `BooleanOption` / `EnumOption` — les 13 réglages

**Appelé** : `new OptionCategory(MOD_ID, prefix + "category")` (`JourneymapOptions.java:33`),
`new BooleanOption(category, "<id>", "<clé>", defaut).setSortOrder(n)` (`:35-47`),
`new EnumOption<>(…)` (`:35-37`, `:47`).

**Réalité** : **couvert**, et c'est le seul des huit qui le soit vraiment :

```rust
// horizon-mod-vocab/src/parts/settings.rs:21
fn register_setting(&mut self, setting: SettingSpec) -> Result<(), SettingError>;
// host/config.rs:209-224
fn setting_bool(&self, key: &str) -> Option<bool>;
fn setting_choice(&self, key: &str) -> Option<u32>;
```

`SettingKind::Toggle { default }` prend un booléen et `SettingKind::Choice { options, default }`
(`content/mod_settings.rs:19-24`) une liste de clés de traduction plus un index — exactement les deux
formes des 13 options. **Deux écarts, tous deux dans le code :**

1. **les ids JourneyMap ne sont pas des clés valides** : `borderFullscreenStyle` porte des
   majuscules, que le host refuse (`SettingError::InvalidKey`, `:181`, contrôle `:172-179`). D'où
   [`options::Key::setting_key`] (`border_fullscreen_style`) à côté de
   [`options::Key::id`] (`borderFullscreenStyle`), et [`options::is_valid_setting_key`] qui applique
   la règle du host.
2. **le refus d'une valeur hors bornes est le même** : Java ne peut pas en avoir (un `EnumOption`
   tient un `T`), le host refuse un `default` qui n'est pas dans ses `options`
   (`SettingError::InvalidChoice`, `:189-193`), et [`options::Key::parse`] refuse un mot qui n'est pas
   dans la liste en nommant la liste (`OptionRefusal::NotAChoice`). Les trois s'accordent.

**Ce que le port ne fait pas** : il n'enregistre rien — `register_setting` est un appel de
`Registrar`, et la déclaration appartient au point d'entrée du mod, pas à ce module. Il fournit les
13 `SettingSpec` déguisés en trois valeurs sûres (clé, valeur par défaut avec sa ligne, liste de
choix et index par défaut).

---

## 9. L'info slot (`com.minecolonies.coremod.journeymap.currentcolony`)

**Appelé** : `event.register(MOD_ID, "<clé>", 2500, ColonyBorderMapping::getCurrentColony)`
(`JourneymapPlugin.java:82`) ; la valeur est `colony.getName()` ou `""`
(`ColonyBorderMapping.java:58-63`).

**Réalité** : rien. Un « info slot » est une ligne de texte sur le HUD de la carte, rafraîchie tous
les 2 500 ms. Le HUD de Horizon se dessine à la main (`render_gui_post` + `Draw::text`,
`host/draw.rs:70`) : la valeur est calculable, l'emplacement ne l'est pas. La constante
`markers::INFO_SLOT_PERIOD` (2 500) et la clé sont déjà mesurées; le calcul — la colonie sous le
joueur, `""` sinon — est une ligne que ce module n'a pas reprise parce qu'elle n'est pas une règle de
carte mais une lecture du monde (`IColonyManager.getIColony(level, pos)`).

---

## Résumé

| # | Ce qui est appelé | État |
| --- | --- | --- |
| 1 | `show` / `remove` / `removeAll` | **manque** : aucun registre d'overlays ; le port rend la liste à retirer |
| 2 | `PolygonHelper.createChunksPolygon` | **manque** : la seule géométrie non écrite ; le port prend le compte en paramètre |
| 3 | `PolygonOverlay` + `ShapeProperties` / `TextProperties` | **manque** comme objet ; les valeurs sont des données (`overlay`) |
| 4 | `WaypointFactory` + `addWaypoint` / `removeWaypoint` | **manque** : `living_set_waypoint_style` parle d'une entité, pas d'un bloc |
| 5 | `getDataPath` / `border.json` | **couvert autrement** (`data_files`) ; décodage écrit, encodage impossible sans codec |
| 6 | `playerAccepts` | **manque** : c'est un réglage de JourneyMap ; porté comme paramètre (`built`) |
| 7 | les 4 événements + `WrappedEntity` | **manque** ; le port nomme les 6 entrées, l'appelant les branche |
| 8 | `OptionCategory` / `BooleanOption` / `EnumOption` | **couvert** (`register_setting`), avec deux écarts traités dans `options` |
| 9 | l'info slot | **manque** ; valeur calculable, emplacement non |
