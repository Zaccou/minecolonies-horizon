# Ce qui manque au registre des modèles, et ce que je voulais faire

Chaque entrée dit **ce qui n'est pas possible**, **pourquoi** (avec la ligne), et
**quel code aurait été écrit**. Rien de tout cela n'est du code fictif dans les
`.rs` : ce fichier est la liste des trous.

Les références SDK sont relatives à
`.horizon/sdk/api/crates/horizon-mod-vocab/src/`.

---

## 1. Une peau personnalisée n'a pas de porte vers le service de session

**Ce que Java fait.** `VisitorDataView.getCustomTexture` (`core/colony/VisitorDataView.java:57-81`)
répond d'abord `DefaultPlayerSkin.getDefaultSkin(textureUUID)` (`:65`), puis lance une
requête en tâche de fond : `MinecraftSessionService.fillProfileProperties` (`:71`),
`SkinManager.getInsecureSkinInformation` (`:73`), `SkinManager.registerTexture` (`:76`).
Le champ est ensuite remplacé par la texture vraie. C'est ce `ResourceLocation` que
`RenderBipedCitizen:139-142` lie au modèle `custom`.

**Ce que l'API offre.** Rien qui prenne un UUID et rende une texture. Le dessin
d'entité part de `EntityRenderState` (`client/entity_renderers.rs:36-71`) et les
aides de dessin prennent des sprites d'atlas (`host/client_render.rs:78-91`).

**Ce que j'ai écrit.** `texture::Worn::Skin { uuid }` : le port s'arrête au UUID et
dit que la résolution est à l'hôte. **Ce que je n'ai pas écrit** : un chemin de PNG
inventé à partir du UUID, qui aurait l'air de marcher et donnerait la texture Steve
pour tout le monde.

**Ce que ça coûte.** Un visiteur avec une peau perso garde le modèle `custom`
(la couche joueur vanilla) et rien ne la lui applique. Les citoyens ne sont pas
concernés : leur `getCustomTexture()` est `null` (voir §2).

---

## 2. L'apparence d'un citoyen est de la donnée synchronisée, et une frame n'y a pas accès

**Ce que Java fait.** Tout ce que ce module prend en entrée vit dans les
`EntityDataAccessor` de `AbstractEntityCitizen` : `DATA_TEXTURE` (`:72`),
`DATA_IS_FEMALE` (`:73`), `DATA_MODEL` (`:76`), `DATA_STYLE` (`:81`),
`DATA_TEXTURE_SUFFIX` (`:82`), plus le champ `modelId` (`:88`) et `textureId` (`:93`).
Le renderer les lit directement sur l'entité.

**Ce que l'API offre.** `EntityRenderer::submit` reçoit `EntityRenderState` et un
contexte de dessin, **et aucun `Host`** (« A frame has no `Host` »,
`client/entity_renderers.rs:77`). `EntityRenderState` (`:17-36`) et
`LivingRenderState` (`:38-71`) n'ont aucun champ libre : ni id de modèle, ni index de
texture, ni suffixe, ni style. Aucune méthode de `host/` ne lit la donnée
synchronisée d'une entité ; le seul magasin typé par porteur est
`AttachmentType`/`AttachmentBatch` (`entity/attachment_query.rs:1-40`), et il se
consulte depuis un hook qui a un `Host`, pas depuis une frame.

**Ce que j'aurais écrit.** Un `LivingRenderState { appearance: Option<Appearance> }`
rempli par le moteur, ou une méthode `ClientHost::entity_attachment(entity, key)`.
Avec l'un ou l'autre, `choice::Look` se remplirait dans `submit` comme Java le fait.

**Ce que j'ai écrit à la place.** `choice::Look` est une **entrée** : dix valeurs
explicites, sans accès à l'entité. Le porteur est donc côté `lib.rs` / `wiring` :
une table par id d'entité, remplie dans un hook qui a un `Host` (les neuf accesseurs
de `citizen_handlers::colony::Accessor` sont déjà là pour dire *quand* elle change)
et lue au moment du dessin. **Ce n'est pas un contournement, c'est la couture** — et
tant qu'elle n'existe pas, rien de ce module n'est visible en jeu.

---

## 3. `ModelType` ne porte que la moitié « location » d'un `ModelLayerLocation`

**Ce que Java fait.** `new ModelLayerLocation(new ResourceLocation(MOD_ID, "male_settler"), "male_settler")`
est une **paire** (`core/event/ClientRegistryHandler.java:56-137`). Horizon nomme une
couche par une seule chaîne, `<mod>:<modèle>#<couche>` (`mymod:golem#main`,
`hooks/register_layer_definitions.rs:6-9`), et c'est cette chaîne que
`ClientHost::bake_layer` prend (`host/draw.rs:23`).

**Ce que la table voisine offre.** `render::models::ModelType` garde
`male_layer: "minecolonies:male_settler"` et `female_layer`, **sans la seconde
moitié** (`src/render/models.rs:73-89`). Sa doc dit « its layer half is the same
string », ce qui est vrai mais ne donne pas la chaîne à cuire.

**Ce que j'ai écrit.** `registry::full_layer_id` joint les deux moitiés, en prenant
la seconde dans le chemin de la première. C'est **exact pour les 94 déclarations**
mesurées (0 sur 94 diffèrent) et pour la couche vanilla (`minecraft:player#main`,
déjà complète, laissée telle quelle). **Ce que je n'ai pas écrit** : une table
parallèle de 84 chaînes recopiées — elle aurait divergé de `render::models` au
premier ajout.

**Ce que ça coûte.** Une couche enregistrée par un tiers par
`registry::Registry::register` dont les deux moitiés diffèrent ne peut pas être
exprimée : `layer_id` rendrait la mauvaise chaîne. Il faudrait que `ModelType`
porte la seconde moitié, et ce fichier n'est pas à moi.

---

## 4. Les 82 `createBodyLayer()` sont la tranche suivante, pas un trou

Ce module dit **quelle** couche cuire ; il ne dit pas ce qu'il y a dedans. Les 82
`LayerDefinition` (41 modèles × 2 sexes) viennent des classes
`core/client/model/*.java` — 94 fichiers, 9 168 lignes — qui sont l'objet de la
tranche « les modèles ». Leur enregistrement passe par
`Hooks::register_layer_definitions` (`hooks/register_layer_definitions.rs:46`) puis
`ClientHost::bake_layer` ; aucun des deux ne manque.

Même remarque pour les neuf raiders (`core/client/model/raiders/`), qui ont leurs
propres couches, leur propre index de texture et leurs propres renderers.

---

## 5. Le `RenderType` d'une peau d'entité (renvoi)

Déjà instruit dans `src/render/MANQUANT.md` §1 : une peau de citoyen est un PNG
autonome lu par `entityCutoutNoCull`
(`api/client/render/modeltype/CitizenModel.java:30`), pas un sprite d'atlas. Non
répété ici pour ne pas tenir deux listes du même trou. La conséquence pour ce
module est nulle : il rend des **chemins**, et c'est le dessin qui les lie.
