# Ce qui manque a l'API, et ce que je voulais faire

Chaque entree dit **ce qui n'est pas possible**, **pourquoi** (avec la ligne), et
**quel code aurait ete ecrit**. Rien de tout cela n'est du code fictif dans les
`.rs` : ce fichier est la liste des trous.

Les references SDK sont relatives a
`.horizon/sdk/api/crates/horizon-mod-vocab/src/` ; les references Java a
`minecolonies-src/src/main/java/com/minecolonies/`.

---

## 1. `render::states::Condition` ne sait pas dire trois portes

**Ce que Java fait.** Trois des 21 modeles portes lisent une entree que l'enum de
`src/render/states.rs` n'a pas :

| Regle Java | Fichier | Ce qu'elle lit |
| --- | --- | --- |
| `!entity.hasItemInSlot(EquipmentSlot.CHEST)` | `FemaleKnightModel.java:78` | l'emplacement de poitrine |
| `showPole` = `!sleeping && isWorking(entity) && entity.getMainHandItem().isEmpty()` | `MaleShepherdModel.java:87` | la main principale, en plus de deux portes connues |
| `!showPole` | `MaleShepherdModel.java:89` | la negation de la ligne au-dessus |

Et trois modeles de l'inventaire (`rest.rs`) lisent une negation du travail :
`!working` (`FemaleMechanistModel.java:113`, `MaleMechanistModel.java:113`),
`!studying` (`FemaleStudentModel.java:102-103`) ; l'enum n'a que `Working`.

**Ce que l'API offre.** `Condition` (`src/render/states.rs:134-161`) a onze
variantes, toutes construites sur `Ctx { marks, sleeping, hat }`
(`:121-131`) — aucune ne lit un emplacement d'equipement.

**Ce que j'ai ecrit.** `client_models::marks::Rule` enveloppe `Condition` pour les
30 regles qu'il sait dire, et ajoute les trois qu'il ne sait pas :
`Rule::ChestEmpty`, `Rule::StaffOut`, `Rule::NotStaffOut` (`marks.rs:51-78`), avec
`Frame { state, chest_empty, main_hand_empty }` (`marks.rs:118-140`).

**Ce qu'il faudrait.** Trois variantes dans `Condition` et deux champs dans `Ctx` ;
`Rule` disparaitrait alors, et les 64 modeles de `rest.rs` pourraient ecrire
`!Working` au lieu de la chaine `"!Working"`. **Ce que je n'ai pas fait** :
modifier `src/render/states.rs`, qui appartient a une autre tranche.

**Ce que ca coute.** Un appelant qui n'a pas les deux booleens ne peut pas animer
le plastron de la garde ni le baton du berger : les deux regles restent visibles
en permanence au lieu de suivre l'equipement.

---

## 2. Une image n'a pas d'acces a l'entite, donc `Frame` se remplit dehors

**Ce que Java fait.** `setupAnim(entity, ...)` recoit l'entite : il lit
`entity.getPose()`, `entity.getRenderMetadata()`, `entity.getItemBySlot(HEAD)`,
`getMainHandItem()`, `hasItemInSlot(CHEST)`, et la `CitizenDataView` pour
`displayHat` (`CitizenModel.java:114-123`).

**Ce que l'API offre.** Un renderer d'entite recoit `EntityRenderState` et un
contexte de dessin, **et aucun `Host`** (« A frame has no `Host` »,
`client/entity_renderers.rs:77`) ; `LivingRenderState` (`:38-71`) n'a que des
champs fixes, aucun emplacement d'equipement.

**Ce que j'ai ecrit.** `Frame::from_entity(marks, sleeping, hat, chest_empty,
main_hand_empty)` : le port prend les cinq reponses, il ne les cherche pas. C'est
le meme choix que `crate::model_registry` (`MANQUANT.md` §2 de cette tranche) :
la donnee synchronisee se lit la ou l'hote la donne, pas dans une image.

**Ce que ca coute.** Rien tant que `src/render/entities.rs` dessine le citoyen
avec le modele du joueur (voir §3) ; des que la couche du mod sera cuite, il
faudra que l'appelant remplisse `Frame`.

---

## 3. Le renderer du citoyen cuit encore le modele du joueur, pas le notre

**Ce que Java fait.** `RenderBipedCitizen` prend le modele du type de citoyen :
`getModelType(...).getFemaleModel()` ou `.getMaleModel()` selon `entity.isFemale()`
(`RenderBipedCitizen.java:82-83`), donc la couche `minecolonies:male_settler`
pour un colon.

**Ce que l'API offre.** `crate::render::entities::Renderer` sait nommer un modele du
mod — `Model::Own("minecolonies:mercenary")` (`src/render/entities.rs:438`) — et
`register_layer_definitions` accepte nos 21 `LayerDefinition` (c'est ce que
`register_layers` rend).

**Ce que j'ai ecrit.** `register_layers` (`mod.rs:443-450`) et rien d'autre : la ligne du
citoyen est `model: Model::Player` (`src/render/entities.rs:151`), dans un fichier
qui n'est pas le mien.

**Ce qu'il faudrait.** Une ligne `Model::Own` par type de citoyen dans
`src/render/entities.rs`, choisie par `crate::render::models::ModelType::layer`.
**Ce que je n'ai pas fait** : toucher `src/render/entities.rs`, qui appartient a
la tranche du rendu.

**Ce que ca coute.** Les 21 couches sont enregistrees et **personne ne les cuit** :
un citoyen continue d'etre dessine comme le joueur vanilla. C'est le meme trou que
`raider_models::MANQUANT.md` §5 decrit pour les neuf raiders.

---

## 4. `LayerDefinition` ne porte pas de visibilite

**Ce que Java fait.** 76 des 82 constructeurs de citoyens cachent le chapeau de la
grille (`hat.visible = false`, `MaleSettlerModel.java:18`) — la propriete est sur
le `ModelPart` cuit, pas sur la definition de couche.

**Ce que l'API offre.** `LayerDefinition` (`client/model_layers.rs:478-500`) n'a
que le maillage et la taille de texture ; `ModelPart` a `visible`
(`:553-600`).

**Ce que j'ai ecrit.** `Model::bake` fait les deux gestes de Java dans l'ordre de
Java : `bake_root` puis `part_mut(..HIDDEN_PART..).visible = false` (`mod.rs`).

**Ce que ca coute.** Un enregistrement de couche ne peut pas cacher une partie ;
il faut cuire pour le faire. C'est deja ecrit dans `raider_models/MANQUANT.md` §2,
et ce module ne fait que confirmer la limite sur 18 modeles de plus.

---

## 5. La lance n'a pas de couche, et le port ne peut pas en inventer une

**Ce que Java fait.** `SpearModel.createLayer()` (`SpearModel.java:31-50`) construit
la lance ; **aucun appelant** : `RendererSpear` cuit la couche vanilla
`ModelLayers.TRIDENT` (`RendererSpear.java:37`) et passe l'arbre entier au
constructeur (`SpearModel.java:25-29`), qui le stocke sans `getChild`.

**Ce que j'ai ecrit.** La geometrie exacte (`objects::SPEAR`, 3 parties, 4 boites)
et une entree `spear` dans `MODELS`, avec `hides_hat_at: None` et la grille vide.
`RAPPORT.md` §6 le dit : c'est du code mort cote Java.

**Ce qu'il faudrait, si on veut que la lance s'affiche.** Une `ModelLayerLocation`
`minecolonies:spear#spear` dans `ClientRegistryHandler`, et `RendererSpear` qui
cuit cette couche au lieu de `TRIDENT`. **Ce que je n'ai pas fait** : inventer un
identifiant de couche que le mod ne declare pas — le port rend la couche sous
`minecolonies:spear#spear` parce que c'est ce que `register_layers` fait de toute
ligne de `MODELS`, et `RAPPORT.md` dit qu'aucun renderer ne la demande.

**Ce que ca coute.** Rien de visible aujourd'hui (la lance est deja dessinee comme
un trident) ; mais la couche portee n'est demandee par personne.

---

## 6. Un `ModelPart` n'a pas de nom, donc une regle est un chemin

**Ce que Java fait.** `body.getChild("dress")` : deux parties de meme nom dans des
parents differents sont distinctes (`head/Hat` et `body/Hat` existent, par exemple
`FemaleChickenHerderModel` a un `head/Hat` et un `body/seedsBag`).

**Ce que l'API offre.** `ModelPart` n'a pas de champ nom ; l'identite est l'adresse
(`client/model_layers.rs:553-600`), et `get_child_mut(name)` prend le nom du
**parent**.

**Ce que j'ai ecrit.** `apply` descend un chemin `parent/enfant`
(`marks.rs:324-345`), avec une recursion et un refus nomme quand un maillon manque
(`Refusal::MarkPathMissing`, avec la ligne Java).

**Ce que ca coute.** Une regle ne peut pas viser deux enfants de meme nom sous le
meme parent (impossible en Java aussi, `addOrReplaceChild` remplaçant). Rien a
demander a l'API.
