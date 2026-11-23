# RAPPORT — modeles des entites de raid (`src/raider_models`)

Portage de `core/client/model/raiders/` : **9 fichiers Java, 1 235 lignes** et
leurs trois bases (`AmazonModel`, `NorsemenModel`, `EgyptianModel`).

## 1. Fichiers livres

| Fichier | Lignes | Ce qu'il porte |
| --- | --- | --- |
| `mod.rs` | 651 | la table des 9 modeles, `Model::{id, mesh, layer_definition, bake}`, `from_layer`, `register_layers` (le raccord registre), `Base`, `Refusal` re-exporte |
| `mesh.rs` | 602 | `Part`/`Cube`/`Pose`, la grille de vanilla en 7 parties, `build()` vers `MeshDefinition` du SDK, `part`/`part_mut` |
| `anim.rs` | 722 | les 4 classes d'animation, `DRIVEN` (les entrees reellement lues), `java_remainder`, `java_max`, `sin_pi`, `strip_sway`, `strip_angle`, `golden_strip_angle`, `jaw_angle` |
| `amazon.rs` | 257 | `ModelAmazon` (12 parties, 36 boites), `ModelAmazonChief` (21, 83), `ModelAmazonSpearman` (11, 36) |
| `norsemen.rs` | 271 | `ModelShieldmaiden` (10, 21), `ModelArcherNorsemen` (8, 18), `ModelChiefNorsemen` (15, 135) |
| `egyptian.rs` | 105 | `MUMMY` (14, 13 — sert les deux momies), `PHARAO` (20, 38) |
| `MANQUANT.md` | 139 | les 7 manques d'API, chacun avec ce qu'il faudrait |
| **total Rust** | **2 608** | **111 parties, 380 boites distinctes** |

Ce que le module decide : **quelles parties** (nom, parent, pose), **quelles
boites** (`texOffs`, origine, taille, `CubeDeformation`, miroir), **quelles
animations** (4 classes) et **dans quel etat** (marche/attaque/mort : cf. §4).

## 2. Verification

Commande demandee, dans l'arbre du depot, sous le verrou des agents :

```
$ flock -w 1800 /home/zaccou/.port-build.lock cargo test -j 2 --lib raider_models
   Compiling ported-minecolonies v0.1.0 (.../port-minecolonies)
    Finished `test` profile [unoptimized + debuginfo] target(s)
     Running unittests src/lib.rs

test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

`exit=0`, **0 erreur**, 47 tests verts. Le crate entier compile (bilan de cette
execution : aucune erreur).

Cette commande a echoue plusieurs fois pendant la session, toujours sur le meme
fichier d'une **autre** session — `src/network_messages/catalogue.rs`, une
meta-variable `$side_at:literal` puis des `no rules expected Effect` : 134 erreurs
la premiere fois, 6 la derniere. Ce fichier oscille entre un etat valide et un
etat casse au fil des sauvegardes de sa session ; **aucune de ses erreurs ne cite
`raider_models`**, et la commande ci-dessus passe des que son etat est valide
(deux executions vertes, dont une apres la derniere modification du module).

Deux verifications mecaniques, independantes du compilateur, rejouees apres la
derniere modification — elles relisent le Java et le Rust et comparent :

- boite par boite, dans l'ordre, fichier Java par fichier : **380 / 380
  identiques** (`texOffs`, origine, taille, croissance, miroir) ;
- partie par partie : **111 / 111 identiques** (nom, parent, `offset` /
  `offsetAndRotation` et ses 3 ou 6 flottants).

## 3. Les 47 tests

| Fichier | Tests | Ce qu'ils prouvent |
| --- | --- | --- |
| `mesh.rs` | 10 | la grille de vanilla (7 parties, ordre, 1 boite chacune) ; le chapeau est la seule partie qu'aucune table ne reecrit ; les 3 formes de boite (`cube`/`grown`/`mirrored`/`grown_mirrored`) ; la pose garde l'ordre d'axes de Java ; une table hors ordre rend `ParentMissing` et **nomme** le parent ; un parent vanilla suffit sans le redeclarer ; les 9 tables se montent et **chaque boite cuit 6 faces** ; `ModelPart` n'a pas de nom (identite par adresse) ; `Refusal` dit ce qu'il refuse |
| `anim.rs` | 23 | le `%` de Java (signe du dividende) et son identite sur la plage atteinte ; `Math.max` vs `f32::max` sur `NaN` et sur `-0.0` ; `sinPi` ; periode 60 ticks du balancement des bandelettes et son amplitude ; contre-rotation `-1.1 * bras` ; bande doree = `-max(jambes)` ; machoire : periode 40, ouverture 0.2–0.4, glissement ±0.05 ; les 5 decalages amazon ; **l'amazone decalee deux fois** (`head` a -6, jambes a 5.5, bras a -2) ; **sans remise a zero les poses s'accumulent** ; les norses ne bougent pas ; une momie dont les bandelettes suivent le bras et l'horloge ; l'archer momie s'anime comme la momie ; le pharaon pose sa bande depuis ses jambes et sa machoire depuis l'horloge ; une partie absente donne un refus nomme ; **aucun raider ne lit l'attaque ni la mort** ; seul le pharaon lit la marche, et par ses jambes ; les 3 lignes de `DRIVEN` tombent sur un vrai modele |
| `mod.rs` | 14 | 9 modeles, 9 couches uniques ; l'id est `<mod>:<nom>#<nom>` ; **les 9 tombent sur une ligne de `crate::render::entities`** ; 125/393 comptes (111/380 distincts) ; les deux momies partagent une table ; le chapeau est visible dans le maillage et cache apres `bake` ; chaque partie et chaque ligne de chapeau portent leur `fichier.java:ligne` ; l'animation suit la classe de base (3/3/2/1) ; les 9 tailles de texture mesurees et reprises par `LayerDefinition` ; `register_layers` remplit 9 couches uniques ; `from_layer` accepte les 3 ecritures et refuse le reste ; les 6 parties que Java reecrit sont la |

## 4. Ce qui est couvert, et ce qui ne l'est pas

**Couvert** : la geometrie exacte, les poses, les deux regles d'animation qui
existent, la table des entrees lues, le raccord au registre et au renderer, et
la refutation des deux premisses fausses du brief (9 fichiers mais **8
maillages** ; « marche/attaque/mort » mais **seule l'horloge et l'angle des
jambes** sont lus).

**Non couvert, volontairement** (detail dans `MANQUANT.md`) :

- **rien n'est dessine** : `Model::bake` rend un arbre de `ModelPart`, un
  renderer doit le poser et l'envoyer a `BlockEntityDrawContext::model_part` ;
- **la marche de vanilla n'est pas ecrite** : `HumanoidModel.setupAnim` n'est pas
  dans le SDK (`MANQUANT.md` §3). `Anim::apply` suppose la marche deja posee dans
  l'arbre, comme Java la lit apres son `super` ; sans elle, seule la bande doree
  du pharaon reste droite (§2) ;
- **aucune texture, aucun fichier, aucun appel a l'hote** : le PNG de chaque
  raider est deja choisi dans `crate::render::entities` ;
- **la ligne `hat` de vanilla** n'a pas de source dans la tranche (les 6 autres
  sont recoupees par `ModelShieldmaiden.java:25-70`) — `MANQUANT.md` §1.

## 5. Manques d'API rencontres

Sept, dans `MANQUANT.md`, avec ce qu'il faudrait pour chacun. Les trois qui
changent un design :

1. `HumanoidModel.createMesh` n'est pas dans le depot → la ligne `hat` de la
   grille de vanilla est la seule non sourcee (§1) ;
2. `MeshDefinition`/`LayerDefinition` ne portent pas de visibilite → cacher le
   chapeau est un second geste, apres `bake_root` (§2) ; et `ModelPart` ne porte
   pas son nom — il vit dans les `children` du parent, comme en Java : toute
   regle d'animation doit donc garder des `&'static str` et refaire la recherche
   a chaque image (c'est ce que fait `mesh::part`) ;
3. `LivingRenderState` n'a pas d'`attack_time` → une animation de coup est
   impossible aujourd'hui (§4), mais **aucun des neuf modeles ne la lit**, donc
   rien n'est perdu ici.

## 6. Ce que la verification a corrige

La premiere execution a trouve trois choses, dont **un vrai defaut du code** :

1. **defaut reel** : `from_layer` ne reconnaissait que `amazon` et
   `minecolonies:amazon#amazon`, pas la forme que `crate::render::entities`
   ecrit (`minecolonies:amazon`) — donc le raccord entre les deux tranches
   renvoyait 0 sur 9. Corrige dans le code : les trois ecritures sont acceptees,
   et un nom qui ressemble mais designe autre chose (`#chest`, `barbarian`) reste
   refuse ;
2. attente fausse dans un test : `-max(-0.3, -0.1)` vaut `+0.1`, pas `+0.3` ;
3. test faux : il prenait `left_arm` pour un parent « absent », alors que c'est
   une partie de vanilla donc un parent valide — remplace par `hairback1`.

Aucune de ces corrections n'a consisté a reecrire une attente pour faire passer
le code : la premiere est un changement de comportement, les deux autres
corrigeaient mes propres erreurs de calcul et de choix de donnee.

## 7. Blocage rencontrait, et qui appartient a une autre session

Pendant une bonne partie de la session, `cargo check --lib` echouait avec
**134 erreurs, toutes dans `src/network_messages/catalogue.rs`** (une
meta-variable `$side_at:literal` d'une macro), ce qui arretait rustc **avant**
la verification des types des autres modules : mon module n'etait alors ni
verifie, ni present dans le binaire de test (`--list` : 0 test `raider_models`).
Je n'ai pas touche a ce fichier. Pour ne pas rester bloque, j'ai type-checke mon
module dans une crate isolee — `Cargo.toml` et `Cargo.lock` du depot (donc les
memes dependances, resoluble hors ligne), `src/raider_models` en lien symbolique,
`src/render/entities.rs` recopie **sans son propre bloc `#[cfg(test)]`** (ses
tests verifient `render::models`, un troisieme module), le meme repertoire
`target` et le meme `flock` :

```sh
mkdir -p /tmp/rmcheck/src/render && cd /tmp/rmcheck
cp $R/Cargo.toml $R/Cargo.lock . && ln -s $R/.horizon .horizon
ln -s $R/src/raider_models src/raider_models
sed '/^#\[cfg(test)\]/,$d' $R/src/render/entities.rs > src/render/entities.rs
printf 'pub mod entities;\n' > src/render/mod.rs
printf 'pub mod raider_models;\npub mod render;\n' > src/lib.rs
CARGO_TARGET_DIR=$R/target cargo test --offline -j 2 --lib raider_models
# test result: ok. 47 passed; 0 failed
```

C'est la que les 3 defauts du §6 sont sortis (le vrai, `from_layer`, n'aurait
ete vu par aucun test isole du reste : c'est le raccord avec
`crate::render::entities` qui le revelait). La session voisine a corrige son
fichier entre-temps : la commande du §2, lancee dans l'arbre du depot, passe
aussi, et **le crate entier compile**.

## 8. Ecart au budget de lignes

**2 608 lignes** au lieu de 800-1 100 : 633 de tables de boites (393 boites × une
ligne + 125 en-tetes de parties), le reste en doc, regles et 47 tests. Le budget
est hors d'atteinte tant que les boites sont du Rust (633 + 47 tests depasse deja
1 100). La sortie propre est decrite en `MANQUANT.md` §6 : `MeshDefinition` et
`LayerDefinition` sont des types `Wire` (serialisables), donc les 9 maillages
peuvent vivre en JSON dans `data/`, charges par le registre ; ce module
retomberait a ~1 000 lignes. Je ne l'ai pas fait : `data/` n'est pas ma tranche.

## 9. Portee du changement

Six fichiers Rust ecrits ou corriges, tous dans `src/raider_models`, plus
`MANQUANT.md` et ce rapport. **Aucun autre fichier touche** (`lib.rs` apparait
modifie dans `git status` par une autre session ; `pub mod raider_models;` y
etait deja a mon arrivee). Aucun commit.
