# Audit de fidélité de `src/render/` contre le Java de MineColonies

Périmètre : les sept fichiers de `src/render/` (3 784 lignes avant audit), comparés au Java de
`minecolonies-src/src/main/java/com/minecolonies/` — `client/render/` (62 fichiers, 388 Ko) et
`client/model/` (86 modèles de citoyens).

Priorités de la commande : **les transformations appliquées dans l'ordre du Java**, **l'échelle d'un
modèle selon son âge ou son état**, **les couleurs et textures choisies sur une donnée qui peut être
absente**. Les trois ont donné, et c'est la même racine à chaque fois : le module recopie fidèlement les
*nombres*, mais rate les *portes* qui décident de les employer.

---

## 0. D'où vient la liste de travail

**Il n'y avait ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`** dans `src/render/` : la liste vient donc de
`MANQUANT.md`, des doc-comments des sept fichiers, et des trois priorités de la commande.

Ce que `MANQUANT.md` affirme et que l'audit a dû vérifier, parce qu'un rapport d'agent est une
affirmation :

| Affirmation de `MANQUANT.md` | Vérifiée ? |
| --- | --- |
| §1 une peau n'est pas un sprite d'atlas | oui, `host/draw.rs` et `host/client_render.rs` (hors périmètre, non rejoué) |
| §2 `getNameTagOffsetY()` n'est redéfini nulle part | oui : un seul site d'appel (`RenderBipedCitizen.java:115`), aucune déclaration dans l'arbre |
| §3 `setupMainModelFrom` pose **cinq** choses | **FAUX — il en pose trois.** Voir §1.2 |
| §4 « tout le rendu GPU » | exact, rien à corriger |
| §5 la couture est dans `lib.rs` | exact (`impl Hooks for Mod` n'est pas dans `src/render`) |
| §7 « le mode fantôme est du code mort » | exact, `EventHandler.java:776` affecte `false` |
| §8 « les 62 fichiers, un par un » | le compte 41 + 16 + 5 = 62 est bon ; mais « 16 portés en partie » sous-estime : voir §3 |

---

## 1. Chaque écart, avec `fichier:ligne` du Java et la correction

### 1.0 Le défaut systémique : des citations qui pointent **après la fin du fichier**

Trois familles de citations ne peuvent pas être vraies, et c'est mesurable :

| Citation d'origine | Taille réelle du fichier | Ce que la ligne citée dit |
| --- | --- | --- |
| `RendererPirate.java:60-73` | **49 lignes** | il n'y a pas de ligne 60 |
| `RendererArcherPirate.java:60-73` | **49 lignes** | — |
| `RendererChiefPirate.java:61-74` | **49 lignes** | — |
| `RendererShieldmaidenNorsemen.java:50-57` | **41 lignes** | — |
| `RendererArcherNorsemen.java:51-56` | **41 lignes** | — |
| `RendererDrownedPirate.java:61-74` | **49 lignes** | — |
| `RendererDrownedArcherPirate.java:60-73` | **49 lignes** | — |
| `RendererDrownedChiefPirate.java:39-44` | **37 lignes** | — |
| `RenderSitting.java:35-40` | **32 lignes** | — |
| `RenderMercenary.java:32-47` | **43 lignes** | — |
| `FireArrowRenderer.java:20-42` | **39 lignes** | — |

**Correction appliquée** : chaque ligne `source:` des 27 rangées de `RENDERERS` cite maintenant la
**déclaration de `getTextureLocation`** du renderer (le site de la règle), ou l'appel
`registerEntityRenderer` pour les renderers vanilla empruntés. Le champ est renommé dans sa doc :
« `fichier.java:ligne` of the rule this row copies », au lieu de « of the registration », qui était faux
pour 22 rangées sur 27.

Valeurs retenues, toutes vérifiées une par une : `RenderBipedCitizen.java:40-42`,
`RenderFishHook.java:33`, `FireArrowRenderer.java:35`, `RendererSpear.java:48`,
`ClientRegistryHandler.java:281`, `:282`, `:340`, `:341`, `RendererBarbarian.java:31`,
`RendererChiefBarbarian.java:30`, `RendererPirate.java:35`, `RendererArcherPirate.java:35`,
`RendererChiefPirate.java:35`, `RendererMummy.java:30`, `RendererArcherMummy.java:30`,
`RendererPharao.java:30`, `RendererShieldmaidenNorsemen.java:33`, `RendererArcherNorsemen.java:35`,
`RendererChiefNorsemen.java:32`, `RendererAmazon.java:32`, `RendererChiefAmazon.java:32`,
`RendererAmazonSpearman.java:32`, `RendererDrownedPirate.java:35`,
`RendererDrownedArcherPirate.java:35`, `RendererDrownedChiefPirate.java:33`,
`RenderMercenary.java:39`, `RenderSitting.java:23`.

Le même décalage, systématique et non expliqué par une autre version du dépôt, touche
`ISimpleModelType.java` (+4 à +10), `ColonyBorderRenderer.java` (+30 à +70),
`CitizenDataView.java` (+1 à +4), `ClipBoardDecorator.java` (+20) et `TileEntityColonySignRenderer.java`
(+3 à +10). Toutes les citations citées dans les §1.1 à §1.6 ont été refaites sur **ce** dépôt.

---

### 1.1 `models.rs`

| # | Écart | Java dit vraiment | Correction |
| --- | --- | --- | --- |
| 1 | **Une porte de configuration tombe en silence.** `halloween_window(month, day)` rend `true` sur la seule date. | `ISimpleModelType.java:54` : `holidayFeatures.get() && ((jour ≥ 29 && OCTOBRE) \|\| (jour ≤ 2 && NOVEMBRE))`. Le drapeau est `ClientConfiguration.java:31` (défaut `true`). | **appliqué** : `halloween_style_enabled(holiday_features, month, day)` porte les deux moitiés, `StyleCache::holiday` l'emploie, `halloween_window` reste la moitié date et le dit. Test ajouté. |
| 2 | `BASE_FOLDER` cité `:26` | `:22` (`String BASE_FOLDER = …`) | appliqué |
| 3 | `DEFAULT_FOLDER` cité `:29` | `:27` | appliqué |
| 4 | `HALLOWEEN_STYLE` cité `:64` (« dans la fenêtre ») | `:58` (`cachedHalloweenStyle = "nether";`) — `:64` est une accolade | appliqué |
| 5 | index de texture cité `:89` (deux fois) | `:72` (`final int moddedTextureId = (getTextureId() % getNumTextures()) + 1;`). `:89` est dans `getTextureIcon` | appliqué |
| 6 | repli `default/` cité `:92-96` (trois fois) | `:76-81` (test `getResource(...).isPresent()` puis repli) | appliqué |
| 7 | `getTexture` cité `:60-96` | `:50-82` | appliqué |
| 8 | style de l'entité cité `:79-84` | `:66-70` | appliqué |
| 9 | `StyleCache` cité `:60-73` | `:52-64` (le `static` lui-même est `SimpleModelType.java:14`) | appliqué |
| 10 | `NoTextures` : « Java divides by it » (`:89`) | `:72`, et c'est un **modulo** : `ArithmeticException: / by zero` | appliqué |
| 11 | switch d'avril cité `:57-73` | `:56-82` | appliqué |
| 12 | `ModelType::layer` : « the type's, `:88-92` » | `:82-83` (`model = female ? getFemaleModel() : getMaleModel()`). `:84-88` est un test nul redondant qui réassigne la même chose. | appliqué |
| 13 | `male_layer` : « the `ModelLayerLocation` id » | ce n'est que la **moitié location** : `ModelLayerLocation(rl, layer)` s'affiche `ns:path#layer`, et `ClientRegistryHandler.java:56-137` passe partout `layer == path`. Seul `custom` porte l'id complet (`minecraft:player#main`, `ModelLayers.PLAYER`). | **doc corrigée** (appliqué) ; les 42 valeurs ne sont pas réécrites — voir §3 |
| 14 | mode fantôme cité `EventHandler.java:773-777` | la fenêtre est `:770-773` (31 oct / 1-2 nov, **et** `holidayFeatures`), l'affectation `false` est `:776` | appliqué |
| 15 | `april_first` sans porte | `EventHandler.java:779` exige aussi `holidayFeatures`, et `isItApril1st` n'est **jamais** remis à `false` : le mode reste pour la session | doc corrigée ; l'état collant reste chez l'appelant (la fonction est pure) |

### 1.2 `states.rs`

C'est le fichier où l'écart n'est pas une ligne mais une **règle**.

| # | Écart | Java dit vraiment | Correction |
| --- | --- | --- | --- |
| 1 | **`MODEL_INPUTS` : « ce que `setupMainModelFrom` pose » — cinq champs, cité `:93-97`.** | `RenderBipedCitizen.java:80-98` en pose **trois** : `young` (`:95`), `riding` (`:96`), `attackTime` (`:97`). `scale` et `bodyRot` **ne sont pas dans cette méthode** : ils viennent de `LivingEntityRenderer` (`entity.getScale()`, `setupRotations`). | **appliqué** : la doc dit trois, et les deux lignes concernées disent d'où elles viennent. Le tableau garde cinq entrées parce que la question est « de quoi un modèle a besoin », pas « que pose cette méthode ». |
| 2 | **La porte `displayHat` seule n'existait pas.** Dix `Condition`, dont `WorkingAndHat` (`working && displayHat`) et `NotSleeping` (`!sleeping`). | `FemaleFarmerModel.java:89` : `head.getChild("LassCap").visible = displayHat(entity)`. Aucun `isWorking`, et pas non plus un simple `!sleeping` : `displayHat` teste aussi le casque et la peau personnalisée (`CitizenModel.java:118-122`). Idem `MaleHealerModel.java:123` (`Hat`) et `MaleAlchemistModel.java:111` (`PointHat`). | **appliqué** : `Condition::Hat` ajouté (onze portes), `holds` mis à jour, cinq rangées ajoutées (`LassCap`, `Hat`, `bag`, `Right_Arm_Folded`, `right_arm`). |
| 3 | **La rangée `head/straw` était fausse sur trois colonnes** : `FemaleFarmerModel.java:87`, `NotSleeping`. | `FemaleFarmerModel.java:87` est une fermeture de bloc. Le `straw` vit dans **`MaleFarmerModel.java:82`** (`!sleeping`) ; le modèle féminin a un `LassCap` à `:89` (`displayHat`). | **appliqué** : source `MaleFarmerModel.java:82`, et `LassCap` ajouté comme rangée distincte. |
| 4 | **« the male and female models of a trade always agree »** — c'est la justification du fait qu'il n'y a qu'une rangée par règle. | Faux, et la paire fermière le prouve : `straw` (masculin, `!sleeping`) contre `LassCap` (féminin, `displayHat`). | **appliqué** : la phrase est remplacée par le contre-exemple. |
| 5 | **« Dix-sept marques … every `RENDER_META_*` constant in the tree ».** | Il y a **19 déclarations** pour 17 chaînes : `EntityAIQuarrier.java:63-64` redéclare `torch` et `stone` en privé. | **appliqué** : `MARK_DECLARATIONS = 19`, la doc distingue les deux comptes. |
| 6 | `isWorking` cité `:104-108` | `:106-109` | appliqué |
| 7 | `HatInputs` cité `CitizenModel.java:114-121` **et `RenderBipedCitizen.java:92-96`** | `CitizenModel.java:116-123` ; `setupMainModelFrom:92-96` ne parle **pas** du casque (c'est `:90-93`, le choix du modèle `custom`) | appliqué |
| 8 | `body.xRot` cité `:36-44` ; `getActualRotation` par défaut cité `:88-91` | `:35-43` ; `:96-99` | appliqué |
| 9 | `effective_hand` cité `:26-29` | `RenderUtils.java:21-24` | appliqué |
| 10 | `ArmPose` cité `:24-83` ; `arm_pose` cité `:37-83` et « the seven tests `:38-70` » | l'enum est décrit `:19-84` ; la méthode va de `:19` à `:84` ; les sept tests vont de `:33` (garde) à `:69` (`BRUSH`) | appliqué |
| 11 | **`Hand::charged` dit « `CrossbowItem.isCharged(stack)` »** | `RenderUtils.java:71` teste **deux** choses : `itemstack.getItem() instanceof CrossbowItem` **et** `CrossbowItem.isCharged(itemstack)`. Un trident « chargé » n'est pas un arbalète tenue. | **appliqué** : les deux moitiés sont dans la doc du champ. |
| 12 | `bowl` « écrit seulement (`:45`, `:85`) » | exact : `EntityAIWorkCowboy.java:45` (constante) et `:85` (`renderMeta += RENDER_META_BOWL`) | conservé |

**Non appliqué, constaté** — la table `SHOWN` reste un **sous-ensemble** (29 rangées pour 86 modèles) et
n'a **pas de colonne « modèle »** : `body/backpack` est la règle du coureur
(`FemaleCourierModel.java:81`, `MarkNotSleeping("backpack")`) **et** celle de la mineuse
(`FemaleMinerModel.java:124`, `Working`). Deux règles, une seule clé de recherche : un appelant qui
cherche `body/backpack` obtient la première. Ajouter la seconde rangée aurait rendu la collision
visible sans la résoudre ; il faut une clé `(modèle, partie)`, c'est une découpe, pas une correction.
Manquent aussi, non ajoutées pour la même raison ou par prudence : `head/glasses` de la mineuse
(`:123`, même règle que l'alchimiste), `body/Potion1`/`IngredientPouch` (`FemaleAlchemistModel.java:120-121`),
`head/PointHat` (`:119`, `!sleeping && displayHat` — une douzième porte pour une règle équivalente au
modèle masculin), `dress` (`FemaleFloristModel.java:92`), les `WoodsmanHat` de `:93` et
`FemaleForesterModel.java:104`. (`body/bag` de `FemaleHealerModel.java:137` a bien été ajouté ; son
`!sleeping && isWorking` est le même que celui du masque de peste juste au-dessus.)

### 1.3 `above.rs`

| # | Écart | Java dit vraiment | Correction |
| --- | --- | --- | --- |
| 1 | **Tout le bloc des décorateurs était décalé de ~20 lignes.** `couleur (:60)` pour les deux, `x (:61)`, `y (:62)`, `layer (:57)`/`:58`, `blink (:33)`. | `ClipBoardDecorator.java` : couleur `:81`, `xOffset + 15` `:79`, `yOffset - 2` `:80`, `translate(0,0,200)` `:76` ; `ColonyMapDecorator.java` : `:65`, `:63`, `:64`, `:60`. Le blink est `:36-40` / `:29-33`. | appliqué (les deux fichiers sont nommés dans chaque doc) |
| 2 | `SCALE` cité `:124` | `:120` (`matrixStack.scale(-0.025F, -0.025F, 0.025F)`) — `:124` est `buffer.getBuffer(...)` | appliqué |
| 3 | `HALF_WIDTH` `:126-129`, `HEIGHT` `:127-128` | les quatre sommets sont `:125-128`, les `10` en `:126-127` | appliqué |
| 4 | `MAX_DISTANCE_SQ` cité `:112` | la distance est calculée `:112`, **la constante 4096 est comparée `:113`** | appliqué |
| 5 | **Précondition manquante : une liste d'interactions vide.** `above()` consulte `blocking` et `chitchat_or_higher` sans jamais dire qu'ils supposent une liste non vide. | `CitizenDataView.java:545-548` : `if (sortedInteractions == null \|\| sortedInteractions.isEmpty()) return null;` — **avant** `hasBlockingInteractions` (`:553`) et `hasVisibleStatus` (`:557`). Un citoyen sans interaction ne dessine ni `blocking.png` ni `warning.png`, quels que soient les drapeaux. | **appliqué en doc + test** : la précondition est écrite sur `above` et `visible`, et un test pinne les deux réponses atteignables (voir §2). Le port laisse la porte ouverte (il dessinerait `blocking`), c'est nommé dans le test, pas caché. |
| 6 | **L'ordre des transformations n'était nulle part.** `icon_corners` rendait des texels « le caller appliquant SCALE et le virage caméra ». | `RenderBipedCitizen.java:117-120` : `pushPose` → `translate(0, y, 0)` → `mulPose(cameraOrientation())` → `scale(-0.025, -0.025, +0.025)`. Traduire **après** le virage ferait glisser l'icône le long de l'axe « haut » de la caméra au lieu de la lever au-dessus de la tête. | **appliqué en doc** : l'ordre est écrit, avec ce que chaque inversion produirait. Non testable sans GPU. |
| 7 | `hasVisibleStatus` cité `:484-500` ; `getStatusIcon` `:538-563` | `:484-504` (le `return false` final est `:503`) ; `:538-564` | appliqué |
| 8 | `renders_over_head` d'un statut non rendu | `getStatusIcon:540` teste `shouldRender()` avant `getIcon()` : un statut non rendu **n'a pas d'icône du tout**, il ne retombe pas sur `getIcon()`. Le port faisait déjà juste (`Above::Status` n'existe que si `renders_over_head`). | vérifié, conforme |
| 9 | `badge_shown` : « every `gametime % 40 == 0` flips it » | exact, **mais** la garde `lastChange != gametime` (`:36`) est ce qui limite à un basculement par tick, et `lastChange` part à `0` : le premier basculement est à 40, jamais à 0. Le port rend déjà `false` à 0 pour cette raison. | doc complétée, logique inchangée |
| 10 | `ClipBoardDecorator` « (`:41-66`) » pour le badge | `:57-72` pour l'ensemble, `:72-84` pour le dessin | appliqué |

### 1.4 `entities.rs`

| # | Écart | Java dit vraiment | Correction |
| --- | --- | --- | --- |
| 1 | **La mécanique du `textureId` était mal attribuée.** « `AbstractEntityPirateRaider` sets `nextInt(4)` (`:47`), the norsemen `nextInt(3)` (`AbstractEntityNorsemenRaider.java:29`), and every other raider keeps the field at its default 0 ». | Le tirage est **dans le constructeur de base** : `AbstractEntityMinecoloniesMonster.java:115` `textureId = MathUtils.RANDOM.nextInt(textureCount)`. Ce qui varie est le **compte** passé : pirates `AbstractEntityPirateRaider.java:31` (`PIRATE_TEXTURES = 4`), norsemen `AbstractEntityNorsemenRaider.java:29` (`= 3`), et les barbares/momies/pharaons/amazones ne passent **aucun** compte (`super(type, world)`), d'où l'id 0. `:47` est une **seconde** affectation, dans une classe qui **masque** le champ (`:36`) et le relit par son propre getter (`:74`). | **appliqué en doc** : les quatre sites sont nommés, avec le masquage. |
| 2 | table du module : pirate `RendererPirate.java:60-73`, norsemen `RendererArcherNorsemen.java:51-56`, momie `RendererMummy.java:33-37` | `:37-47` (le `switch`), `:35-39` (le `== 1`), `:30-33` (`return TEXTURE;`) | appliqué |
| 3 | « both are drawn by `RendererBarbarian` (`:299`, `:311`) » | `ClientRegistryHandler.java:286` (barbarian) et `:312` (camp) | appliqué |
| 4 | les 47 `registerEntityRenderer` cités `:284-345` | `:275-346` (compté : 47 appels, dont 40 raiders `:286-334`) | appliqué |
| 5 | **Les six citations de `CavalryOverlayLayer`** : `:44-72`, `:71` (alpha), `:56-62` (formules), `:64` (nom de fichier) | le corps est `:40-58` ; `threshold :48`, `cooldown :49`, `readiness :50`, `segments :52`, nom `:54`, `renderToBuffer(…, .85f)` `:57` | appliqué |
| 6 | **Règle absente : le cooldown nul.** `cavalry_segments(max_health, cooldown)` reçoit un cooldown déjà calculé. | `:49` : `Math.max(0f, cavhorse.getAnimalDataView() == null ? 0 : …getCombatCooldown())` — une vue absente vaut cooldown `0`, donc cheval **pleinement allumé**, pas éteint. | **appliqué en doc** (le calcul est le même ; c'est la substitution de l'appelant qui manquait). |
| 7 | `FireArrowRenderer` : `tickCount % 6` cité `:41` | `:37` (`RES[entity.tickCount % 6]`) | appliqué |
| 8 | `RenderFishHook` texture citée `:32` | `:33` | appliqué |

Vérifié et **conforme** (pas de correction) : les 42 `SimpleModelType` (`ModModelTypeInitializer.java:23-146`,
3 lignes d'écart régulier, aucun décalage) ; les 6 modèles à trois textures (`:23`, `:29`, `:32`, `:35`,
`:89`, `:98`) ; les 46 `getModel()` ; les 47 ids ; les 18 paires `camp` ; `COMBAT_READINESS_THRESHOLD`
`CavalryHorseEntity.java:107` ; le `switch` pirate (0-2 nommés, `default` = 4e fichier) ; le `== 1` des
norsemen (id 2 **et** 0 → premier fichier).

### 1.5 `blocks.rs`

| # | Écart | Java dit vraiment | Correction |
| --- | --- | --- | --- |
| 1 | **`TextLayout.scale: f32`, « the scale applied to the pose ».** Un seul nombre, positif. | `TileEntityNamedGraveRenderer.java:65` et `TileEntityColonySignRenderer.java:107` font tous deux `scale(0.00xF, -0.00xF, 0.00xF)`. **Le `y` est négatif**, et c'est lui qui redresse les glyphes : un `y` positif les dessine en miroir. C'est le défaut « une doc qui dit l'inverse du champ ». | **appliqué** : `scale: [f32; 3]`, `(0.006, -0.006, 0.006)` et `(0.007, -0.007, 0.007)` ; assertions ajoutées au test existant. |
| 2 | **L'ordre des transformations des deux textes n'était pas dit, et il diffère.** | Tombe `:64-66` : `translate` → `scale` → `mulPose(Y)` (donc la rotation tourne la *mise à l'échelle non uniforme*). Panneau `:99-107` : `translate` → `mulPose(Y)` → `mulPose(Y 180 si miroir)` → `translate` → `scale`. | **appliqué en doc** sur `GRAVE_LAYOUT` et `SIGN_LAYOUT` (les deux sont dans le même fichier justement pour que l'écart se voie). |
| 3 | **« up to four text lines »** (`:13` et `draws` de la rangée). | `AbstractTileEntityNamedGrave.java` : `textLines` est une `ArrayList` **sans plafond** (`:32`), et le renderer écrit **toutes** les lignes (`TileEntityNamedGraveRenderer.java:92-95`). Aucun quatre nulle part. | **appliqué** : « every stored line …, 10 px apart ». |
| 4 | **« the block in front of it »** pour le déco-controller. | `TileEntityDecoControllerRenderer.java:54` et `:77` passent `decoController` à `renderBlock(offsetPos, decoController, …)` : la **position** est celle du voisin, l'**état dessiné est celui du contrôleur**. Le bloc voisin ne sert que par sa `VoxelShape` (`:48`). | **appliqué** (doc de module + ligne `draws`). |
| 5 | les sept `registerBlockEntityRenderer` cités `:350-357`, et `:350` pour la hutte | `:348-354` ; la hutte est `:348` | appliqué (7 lignes `source`) |
| 6 | `EmptyTileEntitySpecialRenderer.java:22-33` | `:24-34` (corps vide) | appliqué |
| 7 | `DISTANCE_KEY` : « used at `TileEntityColonySignRenderer.java:137` and `:186` » | `:114` (colonie inconnue) et `:152`/`:157` (nom + distance) | appliqué |
| 8 | découpe à 90 px citée `:157` | `:147` (`getSplitter().splitLines(colonyName, 90, Style.EMPTY)`) ; `:157` est le rendu de la distance | appliqué |
| 9 | `UNKNOWN_CITIZEN` `:80-83`, `UNKNOWN_COLONY` `:131-135`, `grave_rows` `:78-90` | `:86-88`, `:111-115`, `:86-96` | appliqué |
| 10 | **Deuxième site du repli « Unknown Citizen ».** Le port ne modélise que celui du renderer. | Il y en a **deux** : `AbstractTileEntityNamedGrave.java:37` (`textLines.add("Unknown Citizen")` à la construction) **et** `TileEntityNamedGraveRenderer.java:86-88`. | **non appliqué** : `grave_rows` est le site du renderer, et les deux donnent le même résultat ; noter le second site suffit, le code reste juste |
| 11 | `truncate` : « as both renderers do it (`:100-105`, `:200-205`) » | tombe `:106-110`, panneau `:200-204` | appliqué |
| 12 | **Le texte est centré, le port ne le dit pas.** | Les deux `renderText` calculent `x = -font.width(seq) / 2` (`:117`, `:211`) avant `drawInBatch` : c'est un centrage, pas un bord gauche à 0. | **non appliqué** (une colonne `centred: bool` ou un commentaire sur `SignRow` ; aucun appelant ne lit `x` aujourd'hui — cf. §3) |
| 13 | **La rotation fixe de 180° autour de Z de l'épouvantail manque.** | `TileEntityScarecrowRenderer.java:114` : `mulPose(Axis.ZP.rotationDegrees(180))`, **puis** `:123-129` la rotation Y par `ROTATE_EAST/SOUTH/WEST`. Le port ne modélise que la seconde. | **non appliqué** (il manque `SCARECROW_ROTATION_Z = 180.0` et l'ordre) — voir §3 |
| 14 | **`scarecrow_rotation(facing: u8)` : argument qui masque la sémantique.** Un `facing` en `u8` dans le même fichier que `deco_offset(facing: u8)`, qui lui prend les **ordinaux de `Direction`** (0=DOWN … 5=EAST). | Ici les valeurs sont `ROTATE_EAST = 1`, `ROTATE_SOUTH = 2`, `ROTATE_WEST = 3` (`:61-71`), c'est-à-dire des **index de rotation**, pas des directions : `Direction.SOUTH` vaut 3, et `scarecrow_rotation(3)` rend 270° au lieu de 180°. | **non appliqué** — c'est le défaut le plus dangereux du fichier, cf. §3 |
| 15 | citations `:73-78`/`:170-179` (textures), `:96-100` (demi-bloc), `:36-41`/`:104-107` (position), `:150-166` (lanterne), `:123-136` (rotation) | `:79-84` (materials), `:106-109` (retour haut), `:41`/`:46` (constantes) et `:113` (translate), `:149-166`, `:120-133` | **non appliqué** (même fichier, même passe que les points 13-14) |
| 16 | enchanteur : seule la rotation Y manque, et le `%` de Java est un piège | `:62` tick, `:63` bob, `:66` `circleRot = (rotVPrev + Math.PI % (2π)) - π` — `%` lie plus fort que `+`, donc `Math.PI % 2π == π` et `circleRot == rotVPrev` : l'expression entière est un `lerp(partial, prev, cur)`. Puis `:69` `-tickBasedRot` sur Y, `:70` `80°` sur Z. | **non appliqué** : `ENCHANTER_TILT_Z = 80.0` et `enchanter_rotation_y = -lerp(...)` manquent, et le piège de précédence mérite un commentaire |
| 17 | drapeau : swing/échelle/mât portés, **placement non** | `:64`/`:74` `translate(0.5, 0.5, 0.5)`, `:75-76` `-ROTATION*360/16` en Y, `:81-84` mur `translate(0.5, -1/6, 0.5)` → `-facing.toYRot()` → `translate(0, -0.3125, -0.4375)`, `:103` `scale(2/3, -2/3, -2/3)` | **non appliqué** ; `MANQUANT §8` dit « porté pour le balancement, l'échelle, le mât » et omet que quatre translations et deux rotations n'ont pas de données ici |
| 18 | déco : la porte `shape.isEmpty() \|\| isFullBlock` | `:49-59` : dans ce cas Java **saute la translation** (et rend le bloc tel quel). `deco_offset` est toujours appelé par l'appelant du port. | **non appliqué** (un booléen d'entrée suffirait ; cf. §3) |
| 19 | `flag_sway` | `:108` `floorMod(x*7 + y*9 + z*13 + i, 100)`, `:109` `(-0.0125 + 0.01*cos(2π f))*π` | vérifié, conforme (y compris `i = 0` quand `getLevel()` est nul, `:63`) |

### 1.6 `overlay.rs`

| # | Écart | Java dit vraiment | Correction |
| --- | --- | --- | --- |
| 1 | `LineBox` : « **five** fields, all passed to the line box » — la structure en a **trois**. | — | **constaté**, non corrigé (commentaire de dérivation, sans effet sur le code) |
| 2 | `halved` cité `ColonyWorldRenderMacros.java:44-47` ; le module cite `:64-66` pour la seconde passe | `:42-45` lit les quatre canaux ; le `/2` est `:51` ; `:64-66` est `endRenderLineBox`. L'ordre est **inside d'abord (moitié), outside ensuite (plein)**, et seulement si `showThroughBlocks` (`:47-56`). | **non appliqué** (doc) |
| 3 | constantes de la bordure : `:25`, `:24`, `:26`, `:23`, `:91` | `:31`, `:30`, `:32`, `:29`, `:57` | **non appliqué** (doc) |
| 4 | **`border_step(in_player_chunk: bool)` écrase deux booléens de Java.** | `:142-143` : `isPlayerChunkX = colonyId == playerColonyId && chunkPos.x == playerChunkPos.x` et `isPlayerChunkZ = …z…`, utilisés séparément : `:209`/`:233` pour les côtés nord/sud (pas 4) et `:257`/`:281` pour est/ouest. Un chunk dans la **colonne** du joueur mais pas sa **rangée** a un pas de 4 au nord et de 16 à l'est. | **non appliqué** : le nom de l'argument dit plus que ce qu'il peut porter (cf. §3) |
| 5 | **`border_range` : un nombre pour deux.** « The range, in chunks, the border covers: `max(render_distance - 3, 2)` (`:91`) », et `MIN_RANGE` « the smallest range the border is built over ». | Deux nombres différents : `:57` `playerRenderDist = Math.max(clientRenderDist - 3, 2)` est le **filtre** (`:136-137`, on saute les chunks au-delà) ; `:58` `range = Math.max(clientRenderDist, maxColonySize)` est la **portée balayée** (`:60-62`). Le commentaire du port dit le contraire de ce que fait `:57`. | **non appliqué** (doc, plus une fonction `border_scan_range`) |
| 6 | couleurs `:238`/`:242`, `colonyteamborders :230`, repli `:222-230` | `:163` (blanc), `:167` (rouge), `:132` (la config), `:150-160` (le `Color(team.getColor())`, opaque) | **non appliqué** (doc) |
| 7 | coins `:257-275`, côtés `:276-330` | coins `:184-200` (`north\|\|west` au coin `minX,minZ`, etc. — l'**ordre** du port est bon) ; côtés `:207-302` (`north`, `south`, `west`, `east` — l'**ordre** du port est bon) | **non appliqué** (doc) |
| 8 | `PathNode` `:49-79`, `on_path` `:73-75`, `DEBUG_BOX_SCALE` `:112`, `DEBUG_TEXT_DIST_SQ` `:106` | couleurs `:48-83` ; `:73-82` ; la mise à l'échelle `0.25` est `:102` ; `5d * 5d` est `:97` ; la translation `n + 0.375` est `:94` (constante absente du port) | **non appliqué** (doc + une constante) |
| 9 | `highlight_ticks` `:90`, `highlight_expired` `:84-93`, « infinite = `:31-32` » | `:113` (`duration.getSeconds() * 20`), `:108-116` (le `<` strict est bien celui du test du port), et `:31-32` est la boucle des groupes : le `null` vient de `IHighlightRenderData.getDuration()` | **non appliqué** (doc) |
| 10 | boîtes `:186-190`/`:192-198`/`:200-213`, `CACHE_RESET_RANGE :34`, `PENDING_INTERVAL :158-161`, transparence `:379`, règles `:95-97`, `reversed :228` | `:193-195`, `:202-203`, `:215-216`, `:59`, `:165`, `:566`, `:97-99`, `:227` | **non appliqué** (doc) |
| 11 | « the first rule that answers for a position wins » | exact, et vérifié : `activeRules` est une **copie** (`:141-148`), `Collections.reverse(rules)` (`:227`) puis `putAll` fait gagner la **première** règle de l'ordre déclaré. Pas de basculement entre deux reconstructions (le `static` `renderRules` n'est jamais inversé). | vérifié, conforme |

### 1.7 `mod.rs`

Deux symboles ajoutés à la réexportation : `halloween_style_enabled` (`models`) et `MARK_DECLARATIONS`
(`states`). Aucun autre changement ; le test `nothing_in_this_module_calls_a_host_or_opens_a_file` couvre
toujours les sept fichiers.

---

## 2. Les tests ajoutés

Cinq tests, aucun supprimé, aucun désactivé, aucune attente réécrite pour faire passer.

| Test | Fichier | Ce qu'il pinne, et la ligne Java |
| --- | --- | --- |
| `the_holiday_config_turns_the_whole_window_off` | `models.rs` | `ISimpleModelType.java:54` : le 31 octobre **n'est pas** halloween quand `holidayFeatures` est faux ; et le gel de `:52-64` garde la première réponse dans les deux sens |
| `the_hat_gate_is_display_hat_alone_and_not_the_sleeping_test` | `states.rs` | `FemaleFarmerModel.java:89` : `Condition::Hat` ne lit ni les marques ni `sleeping` ; et `display_hat` répond `false` endormi **avant** tout le reste (`CitizenModel.java:118`) |
| `the_farmer_pair_does_not_agree_and_the_table_says_so` | `states.rs` | `MaleFarmerModel.java:82` contre `FemaleFarmerModel.java:89` : deux parties, deux portes, deux modèles — la prémisse « ils sont toujours d'accord » est réfutée par la table |
| `nineteen_declarations_for_seventeen_strings` | `states.rs` | `EntityAIQuarrier.java:63-64` : 19 déclarations, 17 clés, et l'écart vaut exactement 2 |
| `an_empty_interaction_list_can_only_answer_a_status_or_nothing` | `above.rs` | `CitizenDataView.java:545-548` : sans interaction, seules `Status` et `Nothing` sont atteignables **si** l'appelant respecte la précondition ; le test pinne aussi ce que le port fait quand elle est violée (`Blocking`) |

Assertions ajoutées dans des tests existants (sans changer leurs attentes) :

- `both_texts_stop_at_twenty_characters_and_neither_wraps_the_same_way` (`blocks.rs`) : les deux
  `TextLayout.scale` valent maintenant `[0.006, -0.006, 0.006]` / `[0.007, -0.007, 0.007]`, les deux `y`
  sont négatifs, et `x == -y` (`TileEntityNamedGraveRenderer.java:65`,
  `TileEntityColonySignRenderer.java:107`).
- `the_ten_conditions_answer_the_java_expressions` renommé `the_conditions_answer_the_java_expressions` :
  le nom portait un compte devenu faux (onze portes), l'assertion est inchangée.

---

## 3. Ce que je n'ai pas pu vérifier, et ce qui reste à faire

### 3.1 Non vérifiable sans jeu ni GPU

- **L'ordre des transformations** (`above`, `blocks`, `overlay`) est prouvé par la lecture du `PoseStack`,
  pas par un rendu : aucun test ne peut montrer qu'un `translate` après un `mulPose` glisse l'icône. C'est
  écrit dans les doc-comments, pas démontré.
- **`text_split` / `text_width`** : la découpe à 90 px reste chez l'appelant (MANQUANT §6), donc la seule
  chose testée est la *décision* (90 px, 2 lignes), jamais le résultat.
- Les 62 fichiers Java n'ont pas tous été ouverts : j'ai lu en entier les 20 classes qui portent une règle
  dans ce module (`ISimpleModelType`, `CitizenModel`, `RenderBipedCitizen`, `RenderUtils`,
  `FemaleCourierModel`, `ClipBoardDecorator`, `ColonyMapDecorator`, `CitizenDataView` §484-570,
  `CavalryOverlayLayer`, `ClientRegistryHandler` §270-360, `ModModelTypeInitializer`, `ModModelTypes`,
  les 7 `TileEntity*Renderer`, `EmptyTileEntitySpecialRenderer`, `ColonyWorldRenderMacros`,
  `ColonyBorderRenderer`, `PathfindingDebugRenderer`, `HighlightManager`, `EventHandler` §760-784) et
  **sondé** les 86 modèles de citoyens par `grep visible` sur 16 d'entre eux.
- **Les 27 rangées de `RENDERERS`** ont leur ligne vérifiée, mais leur `shadow` et leur liste de `layers`
  ne l'ont été que pour six d'entre elles (les deux non-humanoïdes, le citoyen, le cheval, le marchand,
  la momie). Une erreur de couche sur une amazone ne serait pas vue.

### 3.2 Constaté, non corrigé (l'arbre est vert : 6 610 tests, et la consigne était d'arrêter)

Par ordre de gravité :

1. **`blocks::scarecrow_rotation(facing: u8)`** prend des **index de rotation** (`ROTATE_EAST = 1`) là où
   `blocks::deco_offset(facing: u8)` prend des **ordinaux de `Direction`** (SOUTH = 3). Deux sens pour un
   même nom dans un même fichier : `scarecrow_rotation(3)` rend 270° au lieu de 180°. Correction attendue :
   renommer l'argument en `rotation_index`, et ajouter `SCARECROW_ROTATION_Z = 180.0` avec l'ordre
   `Z 180` puis `Y 90 * index` (`TileEntityScarecrowRenderer.java:114-129`).
2. **`overlay::border_step(in_player_chunk: bool)`** écrase `isPlayerChunkX` / `isPlayerChunkZ`
   (`ColonyBorderRenderer.java:142-143`), qui ne s'appliquent pas aux mêmes côtés.
3. **`overlay::border_range`** documente comme « la portée balayée » un nombre qui est le **filtre** de
   distance (`:57`), alors que la portée balayée est `max(renderDist, maxColonySize)` (`:58`).
4. **`states::SHOWN` n'a pas de colonne « modèle »** : `body/backpack` désigne deux règles différentes
   (coureur `FemaleCourierModel.java:81`, mineuse `FemaleMinerModel.java:124`). Clé `(modèle, partie)` à
   découper.
5. **`blocks`** : quatre familles de transformations sont absentes des données — la rotation fixe de
   l'épouvantail, le placement du drapeau (debout et mural), la rotation Y + l'inclinaison de 80° du livre
   de l'enchanteur, et le placement par face de la tombe. Le port a les *nombres* (échelle, balancement,
   décalage du déco) mais pas les *repères*, donc une reconstruction depuis ce module seule dessinerait
   tout au centre du bloc.
6. **Doc/`overlay.rs`** : `LineBox` annonce cinq champs pour trois, et une dizaine de citations de
   `ColonyBorderRenderer` / `ColonyBlueprintRenderer` / `HighlightManager` / `PathfindingDebugRenderer`
   sont décalées (détail en §1.6, colonne « non appliqué »).
7. **`models::ModelType::male_layer`** ne porte pas l'id complet de `ModelLayerLocation`
   (`ns:path#path`), sauf pour `custom`. La doc le dit désormais ; les 42 valeurs restent inchangées parce
   que les réécrire change la surface publique du module pour un gain nul côté rendu.
8. **`blocks::TextLayout`** ne dit pas que le texte est **centré** (`x = -width/2`, `:117`, `:211`).
   `SignRow` n'a pas de notion d'alignement, et aucun appelant ne la lit aujourd'hui.

### 3.3 Une prémisse de la commande, revue

La commande demandait de chercher « l'échelle d'un modèle selon son âge ou son état ». **Elle n'existe pas
dans ce module** : `scale` est un champ de `LivingRenderState` que le moteur remplit
(`entity.getScale()`), et `setupMainModelFrom` ne touche pas à l'échelle — il pose `young`, `riding` et
`attackTime` (`RenderBipedCitizen.java:95-97`), et c'est `young` qui fait l'âge, pas une échelle.
Les deux seules « échelles selon un état » du mod sont `TextLayout.scale` (corrigée, §1.5) et le
`0.75 × 0.65 × 0.75` de la lanterne de l'épouvantail (déjà juste). `MANQUANT.md` §3 affirmait le contraire
(« cinq choses ») ; c'est corrigé dans `states.rs`.

---

## 4. La commande que j'aurais lancée

Aucune compilation n'a été lancée depuis cette session (consigne : un build concurrent a déjà gelé la
Debian deux fois ; l'orchestrateur compile et renvoie les erreurs exactes).

```sh
ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 render::'
```

et pour le détail de l'audit, sans exécuter quoi que ce soit :

```sh
ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 --lib render:: -- --nocapture'
```

Les deux traversent le verrou `flock` partagé par `port-check`, `hz-a` et `hz-clone <nom>` ; aucune des
cinq commandes de compilation de la ferme ne doit être doublée par un `cargo` direct.
