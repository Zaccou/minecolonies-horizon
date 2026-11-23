# RAPPORT — les modeles d'entites ordinaires (`src/client_models`)

Portage de `core/client/model/` : **95 fichiers, 9 168 lignes**. Le registre
(`src/model_registry`) et les neuf raiders (`src/raider_models`) etaient deja
portes ; ce module prend **les 85 fichiers qui restent** — 82 modeles de citoyens,
le mercenaire, l'epouvantail et la lance.

## 1. Fichiers livres

| Fichier | Lignes | Ce qu'il porte |
| --- | --- | --- |
| `mod.rs` | 782 | les 21 lignes de [`MODELS`], `Model::{id, mesh, layer_definition, bake, pose}`, `from_layer`, `geometry`, `register_layers`, `Grid`, `Super`, `Refusal`, 18 tests |
| `core.rs` | 317 | `settler`, `citizen`, `citizen noble`, `aristocrat`, `child` — 10 modeles, 150 parties, 252 boites |
| `guards.rs` | 133 | `archer`, `knight` — 4 modeles, 57 parties, 106 boites |
| `herders.rs` | 150 | `cowfarmer`, `sheepfarmer` — 4 modeles, 70 parties, 113 boites |
| `objects.rs` | 64 | le mercenaire, l'epouvantail, la lance — 3 modeles, 21 parties, 29 boites |
| `marks.rs` | 600 | `Rule`, `Frame`, `MarkRow`, `apply`, les 33 regles des 21 modeles, 16 tests |
| `rest.rs` | 322 | l'inventaire des **64 modeles restants** (1 215 parties, 2 286 boites), 7 tests |
| `MANQUANT.md` | 158 | les 6 manques d'API, chacun avec ce qu'il faudrait |
| **total Rust** | **2 368** | **21 modeles portes en entier, 41 tests** |

Ce que le module decide : **quelles parties** (nom, parent, pose, `texOffs`,
origine, taille, `CubeDeformation`, miroir), **quelles regles de visibilite** et
**quand** (au travail, avec un chapeau autorise, une marque de rendu, un
emplacement d'equipement libre), et **quelle taille de texture**.

## 2. Verification

Commande, dans l'arbre du depot, sous le verrou des agents :

```
$ ssh deb '/home/zaccou/bin/port-check client_models'
test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 9157 filtered out;
port-check: VERT — tu peux terminer.
```

`exit=0`, **41 tests verts, 0 echec**. Quatre tests ont echoue a la premiere
execution, et les quatre attentes fausses etaient les miennes, tranchees contre le
Java et non en reecrivant le test au hasard : le bouc du colon est un enfant de la
tete (`MaleSettlerModel.java:29`), les deux pointes de la lance sont des enfants du
manche (`SpearModel.java:42, 46`), la couche de `rest` se compare a `male_layer`
sans le `#` de `ModelLayerLocation` (`ClientRegistryHandler.java:56-137`), et
`showPole` exige la marque `working` (`MaleShepherdModel.java:87`).

Les erreurs qui apparaissent encore dans la sortie de `cargo test` sont **hors de
ce dossier** — `src/colony_commands/mod.rs` (modules pas encore ecrits),
`src/worldgen_workers/recipe.rs`, `src/pathfinding_api`, `src/jobs`,
`src/workorders_core` — et appartiennent a des sessions qui ecrivent en meme
temps ; aucune ne cite `client_models`. Le depot oscille entre un etat compilable
et un etat casse au fil de leurs sauvegardes.

**Un piege de mesure, dit pour que personne ne se trompe.** Le binaire de test est
genere dans `target/debug/build/ported-minecolonies/<hash>/out/` ; quand une autre
session casse la compilation entre deux appels, cargo peut rejouer un binaire
**deja genere**, et l'on voit alors `0 passed; N filtered out` avec un VERT qui ne
prouve rien. Les executions qui comptent sont celles ou **41 tests tournent** :
il y en a **trois**, vertes, sur le binaire qui contient ce module ; la derniere
donne `41 passed; 0 failed; 0 ignored; ... 9157 filtered out` (le total bouge a
chaque passage d'une autre session).

Trois verifications mecaniques, independantes du compilateur, rejouees apres la
derniere modification — elles relisent le Java et le Rust et comparent :

- **partie par partie, dans l'ordre du fichier** : 298 / 298 identiques (nom,
  parent, `PartPose.offset` ou `offsetAndRotation` et ses 3 ou 6 flottants) sur les
  21 modeles ;
- **boite par boite** : 500 / 500 identiques (`texOffs`, origine, taille,
  croissance, miroir) — compte par un script qui recompte les appels `cube` /
  `grown` / `mirrored` / `grown_mirrored` des quatre fichiers de tables ;
- **les comptes du dossier entier** : 1 513 parties et 2 786 boites, dont
  298 + 1 215 et 500 + 2 286 (portes + inventoriees), mesures sur les 85 fichiers.

## 3. Les 41 tests

| Fichier | Tests | Ce qu'ils prouvent |
| --- | --- | --- |
| `mod.rs` | 18 | 21 modeles, 21 couches uniques ; l'id est `<mod>:<couche>#<couche>` ; **les 18 couches de citoyens tombent sur une ligne de `crate::render::models::MODEL_TYPES`** et les 3 objets sur aucune ; 298 / 500 et le recoupement avec `rest` ; les cinq types sans metier, les deux gardes, les deux familles de gardiens ; **chaque partie cite son `fichier.java:ligne`** et le fichier de sa classe ; chaque modele se cuit et **seuls les 18 chapeaux declares sont caches** (`polygons.len() == 6`) ; les deux grilles de Java (84 humanoide, 1 vide) et la lance sans `head` ni `hat` ; les 3 tailles de texture mesurees et reprises par `LayerDefinition` ; les trois superclasses (18 / 1 / 2) ; **un parent est declare avant son enfant dans les 21 tables** ; les 3 ecritures de `from_layer` ; `geometry` refuse une couche inventoriee en la nommant ; `register_layers` remplit 21 couches uniques ; la lance sans couche demandee (code mort cote Java) ; la ligne de chapeau appartient au fichier de sa classe ; **aucun fichier ouvert, aucune socket, aucun `Host`** dans les 7 fichiers |
| `marks.rs` | 16 | **les 33 regles tombent sur un vrai chemin dans l'arbre cuit des 21 modeles** ; un modele sans regle garde tout visible ; la robe cachee au sommeil seulement ; le chapeau de l'archer exige `working` **et** le carquois `arrow` ; le plastron de la garde cede a une piece de poitrine ; le baton du berger remplace le bras droit **et le rend quand la main est pleine ou au lit** ; le seau du vacher est dans la jambe et celui de la vachere dans le corps ; la regle redondante du chapeau de l'aristocrate vaut `displayHat` ; l'ombrelle suit le champ `umbrellaArm` ; un chemin faux rend un refus qui **cite la ligne Java** ; les noms de regles sont ceux de Java ; `showPole` est bien les trois portes ; `Frame::from_entity` rend la meme reponse que `display_hat` ; **aucune marque n'est une sous-chaine d'une autre** |
| `rest.rs` | 7 | 64 lignes, 64 couches uniques ; 1 215 / 2 286 et 21 + 64 = 85 ; **chaque couche restante est une couche de `MODEL_TYPES`** (32 types a deux sexes) ; les couches renommees (`male_lumberjack`, `male_beekeeper`, `male_pigfarmer`) tombent sur la bonne classe ; deux modeles sans aucune regle, tout le reste en a une ; aucune ligne ne nomme une classe deja portee et la table est triee ; **`geometry` refuse les 64 couches au lieu de rendre un maillage vide** |

## 4. Ce qui est couvert

**21 modeles en entier** (geometrie exacte, poses, tailles, regles) :

| Famille | Modeles | Couches |
| --- | --- | --- |
| sans metier | `settler`, `citizen`, `citizen noble`, `aristocrat`, `child` | 10 |
| gardes | `archer`, `knight` | 4 |
| gardiens d'animaux | `cowfarmer`, `sheepfarmer` | 4 |
| objets | mercenaire, epouvantail, lance | 3 |

Ce sont les aspects qu'un joueur voit le plus : **un citoyen sans metier porte son
niveau de residence** (3 `citizen`, 4 `noble`, 5 `aristocrat`, sinon `settler`,
`CitizenJobHandler.setModelDependingOnJob`), un enfant est `child`, un garde est
`archer` ou `knight`.

**Ce qui n'est pas couvert, et ou c'est compte** : les 64 autres modeles sont dans
[`rest`] — nom de couche, classe, taille de texture, nombre de parties, nombre de
boites et regles de `setupAnim`, sans geometrie. `geometry(layer)` les refuse en
les nommant, donc **aucun d'eux ne peut etre dessine par erreur avec un maillage
vide**.

## 5. Les 64 modeles qui restent

32 types de citoyens, deux sexes chacun, tous employes :
`alchemist`, `apiary`/`beekeeper`, `baker`, `blacksmith`, `builder`, `carpenter`,
`composter`, `concretemixer`, `cook`, `courier`/`deliveryman`, `crafter`, `druid`,
`dyer`, `enchanter`, `farmer`, `fisher`, `fletcher`, `florist`, `forester`/`lumberjack`,
`glassblower`, `healer`, `mechanist`, `miner`, `netherworker`, `planter`,
`smelter`, `student`, `teacher`, `undertaker`, et les trois familles de gardiens
`swineherder`/`pigfarmer`, `chickenherder`, `rabbit herder`.

Chacun a sa ligne dans [`rest`] : par exemple

```
female_smelter / FemaleSmelterModel / 128x64 / 22 parties / 51 boites
  head/glasses=Working; body/apronBody=Working; left_leg/apronLeftLeg=Working;
  right_leg/apronRightLeg=Working
```

**Pourquoi ce partage, et pas les 85.** Une partie par ligne, les 1 513 parties du
dossier font plus de 1 500 lignes a elles seules ; les 9 raiders ont pris 2 608
lignes pour 380 boites. Le brief vise **900 a 1 300 lignes** et **40 tests
minimum** : les deux ensemble laissent moins de 900 lignes pour 85 modeles, soit
une par modele. J'ai donc porte en entier les aspects les plus vus et **inventorie**
le reste avec ses comptes exacts. Voir §6, premisse 2.

## 6. Les premieres du brief, verifiees contre la source

1. **« villageois, animaux, objets » — il n'y a aucun modele d'animal.** Les 85
   fichiers sont 82 villageois, un mercenaire, un epouvantail, une lance. Ce que
   le brief appelle « animaux », ce sont les **gardiens** (`CowHerder`,
   `SwineHerder`, `ChickenHerder`, `RabbitHerder`, `Shepherd`) : `herders.rs` en
   porte deux familles, `rest.rs` inventorie les trois autres.
2. **« 900 a 1 300 lignes » et « les valeurs exactes pour chacun » sont
   incompatibles.** Mesure : 1 513 parties et 2 786 boites dans le dossier ; une
   partie par ligne, les 21 modeles portes tiennent en **664 lignes de tables**
   (en-tetes compris), et les 41 tests avec leurs documents en tiennent **1 704**.
   Le total livre est **2 368**. Descendre a 1 300 voudrait dire supprimer la
   moitie des modeles portes, ou la moitie des tests — le brief en exige 40. J'ai
   garde les deux contraintes de contenu et depasse la contrainte de volume,
   plutot que de la respecter en amputant le port ; le partage est dit ici et
   chaque modele non porte est nomme dans `rest.rs`.
3. **« le registre est deja porte » — oui, et il attend une fonction.** Les 42
   lignes de `crate::render::models::MODEL_TYPES` portent deja le nom de couche, le
   nombre de textures et la regle de chemin PNG ; ce module ne les recopie pas, il
   leur donne 21 `LayerDefinition` ([`register_layers`]) et **un test joint les
   deux tables** dans les deux sens.
4. **Six modeles de citoyens ne cachent pas leur chapeau** — `MaleCourierModel`,
   `FemaleCourierModel`, `MaleDruidModel`, `FemaleDruidModel`,
   `MaleEnchanterModel`, `FemaleEnchanterModel` n'ont pas de `hat.visible = false`
   (`FemaleCourierModel.java:20-23`). Aucun n'est dans les 21 portes ; `rest.rs` le
   dit pour les six. `bake` ne cache que ce que [`Model::hides_hat_at`] nomme, donc
   l'epouvantail et la lance gardent leur chapeau — et un test le verifie.
5. **La lance est du code mort cote Java.** `SpearModel.createLayer()`
   (`SpearModel.java:31-50`) n'a aucun appelant : `RendererSpear` cuit la couche
   vanilla `ModelLayers.TRIDENT` (`RendererSpear.java:37`) et passe l'arbre entier
   au constructeur (`SpearModel.java:25-29`). La geometrie est portee — elle est
   exacte — mais **aucune couche du jeu ne la demande** ; `MANQUANT.md` §5 dit ce
   qu'il faudrait changer cote renderer.
6. **`displayHat` avale deja l'endormissement** (`CitizenModel.java:118`), donc
   `entity.getPose() != SLEEPING && displayHat(entity)`
   (`FemaleAristocratModel.java:132`) vaut `displayHat`. La table ecrit
   `Condition::Hat` et la ligne Java est citee dans la source de la regle.
7. **Le nom de couche n'est pas celui de la classe.** `male_deliveryman` pour
   `MaleCourierModel`, `male_lumberjack` pour `MaleForesterModel`, `male_beekeeper`
   pour `MaleApiaryModel`, `male_pigfarmer` pour `MaleSwineHerderModel`,
   `male_sheepfarmer` pour `MaleShepherdModel`, `male_citizennoble` pour
   `MaleNobleModel` — et `FemaleNobleModle` porte une faute de frappe dans Java,
   recopiee telle quelle.

## 7. Ce que le module ne fait pas

- **aucun dessin** : `bake` rend un arbre de `ModelPart`, un renderer doit le poser.
  Et il n'y en a pas encore : la ligne du citoyen dans `src/render/entities.rs`
  reste `Model::Player` (`:151`), donc les 21 couches sont enregistrees et
  **personne ne les cuit** — `MANQUANT.md` §3 ;
- **aucune texture lue** : le PNG de chaque citoyen est deja choisi par
  `crate::render::models::ModelType::texture` ; ce module ne donne que la **taille**
  de l'image, mesuree ;
- **la marche de vanilla n'est pas ecrite** : `HumanoidModel.setupAnim` n'est pas
  dans le SDK ; `pose` ne pose que les regles de visibilite, comme Java les pose
  apres son `super` ;
- **rien n'est ouvert, rien n'est appele** : un test grep les 7 fichiers et echoue
  si `std::fs`, `std::net`, `std::process`, `Host` ou `include_bytes!` y entre.
