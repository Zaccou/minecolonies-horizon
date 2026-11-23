# Ce que le portage des modeles de raider ne peut pas faire

Les neuf fichiers de `core/client/model/raiders/` sont portes : **111 parties,
380 boites, 4 classes d'animation**, dans `src/raider_models/`. Ce fichier dit ce
qui manque **au-dessus**, dans le SDK ou dans une autre tranche, avec ce que
j'aurais voulu faire.

Chaque point a ete verifie contre `.horizon/sdk/api/crates/` et contre le depot.

---

## 1. La grille de vanilla n'est pas dans la tranche

Les neuf `createMesh` partent de `HumanoidModel.createMesh(CubeDeformation.NONE,
0.0F)` (`ModelAmazon.java:26`, `ModelMummy.java:31`, `ModelPharaoh.java:30`, ...)
et n'en remplacent que **six parties sur sept**. La septieme, `hat`, est donc
construite par vanilla, et c'est **la seule ligne de `mesh::HUMANOID` dont le
depot ne contient pas la source** : aucun des neuf fichiers ne l'ecrit, ils se
contentent de la cacher.

Ce qui la verifie quand meme : les six autres lignes sont re-declarees boite pour
boite, avec les memes nombres, par `ModelShieldmaiden.java:137-182` et
`ModelArcherNorsemen.java:223-271` (ces deux modeles repartent de vanilla et en
re-ecrivent les parties telles quelles, en y ajoutant une seconde couche). Le
chapeau n'a pas cet appui.

**Ce qu'il faudrait** : le fichier vanilla `HumanoidModel.java`, ou un
`humanoid_mesh(CubeDeformation, f32)` dans `horizon-mod-vocab`
(`src/client/model_layers.rs` est l'endroit : il porte deja `MeshDefinition`,
`CubeListBuilder` et `PartPose`). En attendant, les nombres du chapeau
(`texOffs(32, 0)`, la boite de la tete grossie de `0.5`) sont ecrits une seule
fois, dans `mesh::HUMANOID`, et signales comme non sources.

## 2. Une couche ne porte pas de visibilite

`hat.visible = false` est la premiere ligne des neuf constructeurs
(`ModelAmazon.java:21`, `ModelMummy.java:23`, ...). Ce n'est pas une propriete du
maillage : `MeshDefinition` et `LayerDefinition` n'ont aucun champ de
visibilite, seuls les `ModelPart` en ont une une fois cuits.

Consequence dans ce portage : `Model::layer_definition()` rend le maillage **avec
son chapeau visible** — c'est ce que Java enregistre aussi — et
`Model::bake()` fait le deuxieme geste de Java, `bakeLayer` puis
`hat.visible = false` (`ModelAmazon.java:18-22`). Un renderer qui cuberait la
couche en appelant `ClientHost::bake_layer` directement, sans passer par
`Model::bake`, dessinerait le chapeau.

**Ce qu'il faudrait** : rien dans le SDK, mais une regle explicite dans la tranche
du renderer — « on pose et on dessine l'arbre rendu par `Model::bake`, pas un
`bake_layer` nu ». Le test `every_model_bakes_and_the_hat_is_hidden_only_after_baking`
garde les deux comportements separes.

## 3. `HumanoidModel.setupAnim` n'existe pas dans le SDK

Aucun des neuf fichiers n'ecrit la marche : tous appellent
`super.setupAnim(...)` (`AmazonModel.java:21`, `ModelMummy.java:111`,
`ModelPharaoh.java:162`) et la marche vient de `HumanoidModel`, que le SDK
n'expose pas. Le SDK donne les entrees (`LivingRenderState.walk_animation_pos`,
`walk_animation_speed`, `y_rot`, `x_rot`, `death_time`) et l'arbre cuit, mais pas
la fonction qui va de l'un a l'autre.

Ce que ce module en fait : `Anim::apply` suppose la marche **deja posee** dans
l'arbre, exactement comme Java la lit apres son `super`. C'est fidèle pour le
pharaon, dont la bande doree prend `-max(rightLeg.xRot, leftLeg.xRot)` : si
personne n'a pose les jambes, la bande reste a `0`, et c'est le seul endroit ou
l'absence se voit.

**Ce qu'il faudrait** : un `humanoid_setup_anim(&mut ModelPart, &LivingRenderState)`
dans le SDK — les quatre formules de la marche (`cos(pos*0.6662)*1.4*speed` sur
les jambes, la moitie sur les bras), les cinq `ArmPose`, `riding`, `crouching`.
Tant qu'il n'existe pas, le renderer de raider doit les ecrire, et ce sera du
code non source (le fichier vanilla n'est pas dans le depot) : c'est le plus gros
trou de la tranche, et il n'est pas dans `raiders/`.

## 4. L'attaque n'a pas de champ

`LivingRenderState` (`crates/horizon-mod-vocab/src/client/entity_renderers.rs:38-71`)
n'a pas d'`attack_time`. C'est deja note dans `src/render/MANQUANT.md` §3.

Pour cette tranche la consequence est nulle : **aucun des neuf modeles ne lit
l'attaque** (`anim::DRIVEN` n'a aucune ligne `Attack`, et un test le dit). Mais
un jour un raider qui leve son arme demandera le champ, et il n'y a pas de
contournement honnete — la pose de bras de Java (`HumanoidModel.ArmPose`) est
dans le meme `setupAnim` absent (§3).

## 5. Le registre est une autre tranche, et elle est vide

`src/model_registry/mod.rs` ne contient qu'une ligne de commentaire. Ce module
lui donne la fonction qu'elle appelle :

```rust
let mut layers: Vec<(String, LayerDefinition)> = Vec::new();
raider_models::register_layers(&mut layers)?;   // 9 entrees, ids <mod>:<nom>#<nom>
```

C'est la forme exacte que `Hooks::register_layer_definitions` collecte
(`crates/horizon-mod-vocab/src/hooks/register_layer_definitions.rs:46`) — soit 9
des 94 `ModelLayerLocation` du mod (`src/game_events/table.rs:443`).

**Tant que personne ne l'appelle**, les neuf raiders gardent leur
`data/minecolonies/horizon/entity_type/<nom>.json`, qui dit
`"template": "minecraft:zombie"` (ou `skeleton`, `drowned`) : ils sont dessines
comme des zombies et non comme des amazones. Ce n'est pas un bug de ce module,
c'est une dependance a une tranche qui n'a pas encore branche le hook.

## 6. Si le budget de lignes compte : les maillages peuvent etre des donnees

Ce module fait **2 571 lignes**, dont **632** pour les seules tables de boites
(393 boites, 125 en-tetes de parties). Les 1 939 autres sont la doc, les regles et
les 47 tests. Un budget de 800-1 100 lignes est hors d'atteinte tant que les
boites sont du Rust : 632 lignes de donnees + 47 tests (≈ 750 lignes) depassent
deja le haut de la fourchette sans une seule regle.

`MeshDefinition` et `LayerDefinition` sont des types `Wire`
(`crates/horizon-mod-vocab/src/client/model_layers.rs:367-375` et `:477-486`) :
**ils se serialisent en JSON**. Les neuf maillages pourraient donc vivre dans
`data/minecolonies/horizon/model_layer/*.json` charges par le registre, et ce
module tomberait a ~1 000 lignes (les regles, la table des 9, les tests). C'est
la seule facon honnete de tenir le budget, et elle appartient a la tranche du
registre, pas a celle-ci : je n'ai pas ecrit dans `data/`.

## 7. Ce qu'un renderer doit faire, dans l'ordre

Ce module decide *quoi* ; rien ici ne dessine. Pour qu'un raider soit dessine
comme en Java, dans cet ordre :

1. `Model::bake()` une fois, et garder l'arbre (le hook le dit : « Bake once and
   keep it ») ;
2. `reset_all_poses()` **avant chaque image** — sans quoi les `-=`
   d'`AmazonModel` s'accumulent (test
   `a_pose_must_be_reset_between_frames_or_it_accumulates` : deux images sans
   remise a zero donnent `-9` au lieu de `-6`) ;
3. la marche de vanilla, quand le SDK la fournira (§3) ;
4. `Anim::apply(&mut root, Frame::at(state.age))` (`state.age` est deja
   « ticks + tick partiel ») ;
5. dessiner avec `BlockEntityDrawContext::model_part`, le sprite de la texture et
   la conversion de cadre `[1.0, -1.0, -1.0]` puis translation `[0.0, -1.501, 0.0]`
   (`register_layer_definitions.rs:33-38`) ;
6. cacher le chapeau : fait par `Model::bake`, pas ici.
