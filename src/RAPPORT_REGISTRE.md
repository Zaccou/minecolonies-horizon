# Raccorder le mod au moteur : `src/lib.rs`

Mission : deux déclarations manquantes qui bloquent tout raider visible. Fichier écrit :
`src/lib.rs` seul (la consigne commune interdit `lib.rs` ; ici c'est la cible). **Aucune
compilation lancée** et aucun commit.

| Ajout | Où | Primitive du SDK | Source Java |
|---|---|---|---|
| L'attribut `minecolonies:mc_mob_damage` | `Mod::register`, `src/lib.rs:169-201` | `AttributesRegistrar::declare_attribute`, `.horizon/sdk/api/crates/horizon-mod-vocab/src/parts/attributes.rs:82-91` | `api/entity/mobs/RaiderMobUtils.java:45` |
| L'écouteur `finalize_spawn` | `Mod::finalize_spawn`, `src/lib.rs:266-268` | `Hooks::finalize_spawn`, `.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated.rs:5675` | `api/entity/mobs/AbstractEntityMinecoloniesRaider.java:367-378` |

---

## 1. L'attribut `minecolonies:mc_mob_damage`

### 1.1 Une prémisse de la mission est fausse : le chemin **n'est pas** préfixé par le namespace

La mission dit « `path` est relatif : `"mc_mob_damage"` donne `minecolonies:mc_mob_damage` ».
**C'est faux, et `MANQUANT.md` M-9 (ligne 275) porte la même erreur.** Mesure :

1. `declare_attribute` qualifie le nom par
   `self.owned_declaration_id(path)`
   (`horizon-mod-api/src/parts/attributes.rs:15`) ;
2. `PartRegistrar::owned_declaration_id` délègue à
   `owned_declaration_id(self.mod_id, name)`
   (`horizon-mod-api/src/parts/owned_namespaces.rs:7-9`) — donc avec le **mod id**,
   `ported_minecolonies`, pas avec les namespaces du manifeste ;
3. `qualified(owner, name)` ne préfixe **que** les noms sans `:` et les préfixe par `owner`
   (`.horizon/sdk/api/crates/horizon-mod-vocab/src/parts/owned_namespaces.rs:14-20`) ;
4. la preuve par le test du SDK lui-même : `owned_declaration_id("bare") == "porter:bare"`
   et `owned_declaration_id("legacy:pot") == "legacy:pot"`
   (`horizon-mod-api/src/parts/owned_namespaces.rs:134-135`) ;
5. la preuve par ce dépôt : `registrar.block_entity_type(hut::TYPE_ID)` passe déjà au chargement
   avec `"minecolonies:hut"` (`src/hut.rs:29`), un id plein dans le même namespace — donc
   `owns_namespace("ported_minecolonies", "minecolonies")` est vrai en pratique, pas seulement en
   théorie.

Donc `"mc_mob_damage"` aurait déclaré `ported_minecolonies:mc_mob_damage`, et
`living_set_attribute_base` aurait continué de refuser l'id que le lot raids écrit
(`minecolonies:mc_mob_damage`). **J'écris donc l'id complet**, comme la mission l'autorise
explicitement, et c'est un id accepté : `owns_namespace` reconnaît `minecolonies` parce que
`horizon-mod.toml:14` le déclare, et un id plein dans un namespace possédé est accepté
(test ci-dessus, `legacy:pot`).

La doc de la primitive dit « `path` in the mod's namespace » (`parts/attributes.rs:59-60`) :
c'est vrai tant qu'un mod ne possède que son propre id, et faux ici, parce que ce paquet
déclare `minecolonies`. La doc et l'implémentation ne disent pas la même chose, et c'est
l'implémentation qui décide.

### 1.2 Ce que le code fait

`src/lib.rs:191-201` — l'id et les trois nombres ne sont **pas** recopiés : ce sont les
constantes que `spawn.rs` lit pour écrire l'attribut.

```rust
registrar
    .declare_attribute(
        entity_mobs::spawn::ATTR_MOB_ATTACK_DAMAGE,          // "minecolonies:mc_mob_damage"
        entity_mobs::constants::MOB_ATTACK_DAMAGE_DEFAULT.v(),
        entity_mobs::constants::MOB_ATTACK_DAMAGE_MIN.v(),
        entity_mobs::constants::MOB_ATTACK_DAMAGE_MAX.v(),
        true,
        Sentiment::Positive,
        AttributeTooltip::default(),
    )
    .expect("`minecolonies:mc_mob_damage` is declared once, in an owned namespace");
```

| Argument | Valeur | Source |
|---|---|---|
| `path` | `entity_mobs::spawn::ATTR_MOB_ATTACK_DAMAGE` = `"minecolonies:mc_mob_damage"` (`src/entity_mobs/spawn.rs:82`) | `RaiderMobUtils.java:45`, namespace `Constants.MOD_ID` |
| `default` | `2.0` (`MOB_ATTACK_DAMAGE_DEFAULT`, `src/entity_mobs/constants.rs:251-254`) | `RaiderMobUtils.java:45` |
| `min` | `1.0` (`MOB_ATTACK_DAMAGE_MIN`, `:256-258`) | `:45` |
| `max` | `20.0` (`MOB_ATTACK_DAMAGE_MAX`, `:260-265`) | `:45` |
| `syncable` | `true` | Java ne l'appelle jamais et laisse le champ vanilla à `true` — **`a verifier` pour la 26.3** |
| `sentiment` | `Sentiment::Positive` | `Attribute.setSentiment` : `Positive` est le variant `#[default]` (`.horizon/sdk/api/crates/horizon-mod-vocab/src/entity/types.rs:1441-1449`) |
| `tooltip` | `AttributeTooltip::default()` | `AttributeDisplay::Ranged` (`#[default]`, `:1489-1498`) et `base_modifier: None` (`:1504-1512`) : la lecture d'un `RangedAttribute` nu |

**Pourquoi `expect` et non un traitement d'erreur.** `register` ne rend rien. Le fichier a un
précédent pour une déclaration dont le mod ne peut pas se passer : `block_entity_part(…).expect(…)`
(`src/lib.rs:206-208`). L'alternative, `RegistrationContext::refuse`
(`.horizon/sdk/api/crates/horizon-mod-vocab/src/parts/owned_namespaces.rs:80-91`), **jette toutes
les déclarations du mod** ; un message qui nomme l'attribut est plus utile que ce silence. Le
refus ne peut venir que d'une faute de configuration (id dupliqué, namespace non possédé,
bornes incohérentes) : `2.0 ∈ [1.0, 20.0]`, donc ni `NotFinite`, ni `InvalidBounds`
(`horizon-mod-api/src/parts/attributes.rs:32-37`).

Le fichier est bien un paquet des deux côtés (`side = "both"`, `horizon-mod.toml:10`) et
déclare la capacité `registries` (`:11`), ce que `declare_attribute` exige
(`WrongSide`, `horizon-mod-api/src/parts/attributes.rs:25-27`).

---

## 2. L'écouteur `finalize_spawn`

La signature générée est **exactement** celle de `spawn::finalize`, aucune adaptation :

```
fn finalize_spawn(&self, host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow
```
(`.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated.rs:5675`, hôte `read`),

et `src/entity_mobs/spawn.rs:591` porte
`pub fn finalize(host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow`. Donc `lib.rs:266-268` :

```rust
fn finalize_spawn(&self, host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
    entity_mobs::spawn::finalize(host, event)
}
```

La liste `use mod_api::…` gagne **quatre** noms, tous utilisés : `AttributeTooltip`,
`FinalizeSpawnEvent`, `Host`, `Sentiment` (`src/lib.rs:134-138`). `Host` manquait parce que le
seul hook à hôte en lecture du fichier est le nouveau.

**Effet de bord mesuré, à dire.** S'abonner à ce hook n'est pas gratuit : sa doc dit
« with one, a copy of the mob for the lend and back »
(`.horizon/sdk/api/crates/horizon-mod-vocab/src/hooks/finalize_spawn.rs:7`). Le mod reçoit
désormais **chaque** `finalizeSpawn` du monde, pas seulement les raiders ; `finalize` parse le
kind et rend `Continue` aussitôt pour tout ce qui n'est pas un des 36
(`spawn.rs:592-596`). C'est le prix d'un écouteur unique pour 36 types, et il est payé en une
lecture de chaîne par mob finalisé.

---

## 3. Ce que j'ai vérifié moi-même (chemin:ligne)

- La primitive et sa signature : `parts/attributes.rs:82-91` ; `Registrar` hérite bien de
  `AttributesRegistrar` : `generated/parts_modules.rs:82`.
- Que la méthode se résout sans importer le supertrait : elle s'appelle en méthode sur
  `&mut dyn Registrar`, comme `block_entity_part` aujourd'hui dans le même fichier (aucun
  `BlockEntitiesRegistrar` n'est importé et ça compile) — rustc ajoute la trait principal et ses
  supertraits aux candidats d'un objet.
- La résolution de l'id, contre l'implémentation **et** contre le test du SDK (§1.1, quatre
  mesures).
- Que `Sentiment` et `AttributeTooltip` sont exportés à la racine de `mod_api`
  (`generated/mod_api_exports_root.rs:80` `pub use entity::types::*;`, `:117`
  `pub use generated::*;` — donc aussi `FinalizeSpawnEvent`), et qu'il n'y a **qu'une** source
  d'export de `Sentiment` (pas d'ambiguïté de glob).
- Que rien d'autre dans `src/` ne déclarait cet attribut et qu'aucun fichier de contenu ne le
  fait : `data/minecolonies/horizon/` ne contient que `block/`, `creative_tab/`,
  `entity_type/`, `item/` — **pas de `attribute/`**.
- Que les trois nombres sont déjà des constantes sourcées, et que `TunedF::v()` est
  `pub const fn` (`src/entity_ai/facts.rs:51-67`).
- Que `spawn.rs:843` affirme `ATTR_MOB_ATTACK_DAMAGE == "minecolonies:mc_mob_damage"` : l'id
  déclaré et l'id écrit sont maintenant **la même constante**, ils ne peuvent plus diverger.
- Les bornes Java : `2.0`, `1.0`, `20` (`RaiderMobUtils.java:45`), et l'ordre des arguments
  `(path, default, min, max, syncable, sentiment, tooltip)`.

## 4. Ce que je n'ai pas pu vérifier — et un manque qui reste

1. **Aucune compilation.** Consigne de la mission : « tu ne lances aucune compilation ».
   `AGENTS.md` du dépôt dit l'inverse (`port-check`, « tu n'as pas fini tant que ce n'est pas
   vert ») : conflit, j'ai suivi la consigne de la mission, qui est la plus récente et la plus
   spécifique. Le conteneur n'a de toute façon **ni `cargo` ni `rustc`** (`which` vide) ; la
   vérification est donc à faire par l'orchestrateur.
2. **`syncable = true` sur la 26.3 d'Horizon.** Mesuré côté Java 1.20.1 seulement (le champ
   vanilla vaut `true`, aucun `setSyncable` sur ce `RangedAttribute`). `a verifier`.
3. **La seconde moitié du blocage, que M-9 ne nomme pas.** Déclarer le **type** d'attribut rend
   l'id légal, mais `living_set_attribute_base` rend `false` « for an attribute the entity type
   does not have » (`.horizon/sdk/api/crates/horizon-mod-vocab/src/host/living.rs:481-483`, `:516-521`).
   **Ce point est traité au §7** : les 36 fichiers de contenu existent maintenant, et leurs 36
   lignes d'attributs sont déclarées en code. Ce qui suit est l'état du 16/11, gardé pour la trace.
   Or les 36 types de raider n'ont **aucun fichier** `data/minecolonies/horizon/entity_type/`
   (`MANQUANT.md` §4 le mesure : seul `citizen.json` existe), donc aucune ligne d'attributs.
   Deux voies, toutes deux hors de mon fichier :
   - le contenu, comme `citizen.json` le fait déjà
     (`"attributes": { "minecraft:max_health": 20.0, … }`), en y ajoutant
     `"minecolonies:mc_mob_damage": 2.0` — c'est la voie cohérente avec §4 ;
   - l'enregistrement, `Registrar::declare_entity_attributes(path, template, Vec<(String, f64)>)`
     (`parts/entity_attributes.rs:63-68`), qui est la forme de Java
     (`core/MineColonies.java:222-258`, 36 `event.put(...)`).
   **Ce n'est pas une contrainte technique qui m'arrête, c'est le périmètre** : l'implémentation
   de `declare_entity_attributes` ne vérifie **pas** que le type existe déjà (elle enregistre
   `(id, template, attributes)` et ne contrôle que l'id, le doublon, la finitude et les doublons
   d'attributs — `horizon-mod-api/src/parts/entity_attributes.rs:128-165`, `:200-216`), donc les
   36 lignes seraient acceptées dès maintenant. Je ne les ai pas écrites parce que la mission en
   demande deux, que la place des 36 lignes (contenu ou code) est une décision d'orchestrateur,
   et que rien ne serait observable tant que les 36 `entity_type/*.json` n'existent pas.
   **Détail à ne pas rater** pour qui les écrira : les ids de la liste ne sont **pas** qualifiés
   (`check_attribute_set` ne touche pas aux noms), donc il faut y écrire
   `"minecolonies:mc_mob_damage"` en entier — un `"mc_mob_damage"` nu ne serait pas trouvé au
   chargement.
   **Conséquence honnête : ce rapport ne prouve pas qu'un raider peut apparaître ; il prouve que
   l'id qu'il écrit est déclaré.** Le reste tient aux 36 `entity_type/*.json` (et à M-8a pour que
   la mêlée blesse).
4. **Aucun test ajouté.** `src/tests.rs` est un autre fichier, et `PartRegistrar` n'est pas
   public : un test de la déclaration demanderait un hôte de registre, c'est-à-dire une
   primitive de test qui n'existe pas. Le test de `spawn.rs:843` couvre l'id, pas la déclaration.
5. **La clé de traduction** `attribute.name.minecolonies.mc_mob_damage` n'est pas créée : la doc
   dit qu'elle n'a pas besoin d'exister pour que l'attribut fonctionne
   (`parts/attributes.rs:62-63`). L'infobulle sera donc une clé brute si elle est affichée.
6. **M-12 reste ouvert** : l'hôte de `finalize_spawn` est en lecture seule, donc le capitaine
   pirate garde `FALLBACK_PIRATE_ARMOUR` hors du chemin de raid. Raccorder l'écouteur ne change
   pas ce manque, il le rend seulement visible en jeu.

## 5. Ce que je n'ai pas touché

- `src/entity_mobs/MANQUANT.md` : sa ligne 275 porte la prémisse fausse du §1.1. Ce fichier est
  à la tranche T3, pas à moi ; la correction est écrite ici, à reporter là-bas.
- `src/entity_mobs/*` (en particulier `spawn.rs`), `Cargo.toml`, `data/`, `assets/`, et tout
  autre module. Le diff se limite à `src/lib.rs` plus ce rapport.

## 6. Manques du SDK, pour la section « manques »

**Aucun nouveau.** Les deux raccordements sont faits avec des primitives déclarées ; rien n'est
inventé. Le seul manque rencontré est celui du §4.3, et **ce n'est pas un manque du SDK** : la
primitive existe (`declare_entity_attributes`) et le contenu a une forme (`citizen.json`). C'est
un travail de contenu pour l'orchestrateur. **(Depuis, fait au §7, en code et non en contenu —
pour une raison mesurée qui interdit la voie du contenu.)**

---

# 7. Suite : les 36 jeux d'attributs d'entité

Le manque du §4.3 est fermé : les 36 fichiers `data/minecolonies/horizon/entity_type/*.json`
existent (commit `6983dd98`), et `register` déclare leur ligne d'attributs.

## 7.1 Avant / après

| | Avant | Après |
|---|---|---|
| `minecolonies:mc_mob_damage` (le type) | déclaré (§1) | inchangé |
| la ligne du type `minecolonies:barbarian` | celle du contenu = celle de `minecraft:zombie`, **sans** `mc_mob_damage` | la même, **plus** `mc_mob_damage = 2.0` |
| `living_set_attribute_base(…, "minecolonies:mc_mob_damage", …)` | `false` → `Refusal::Attribute`, raider retiré | accepté : le type a l'attribut |

`src/lib.rs:279-290` — une boucle, une table :

```rust
for path in RAIDER_ENTITY_TYPES {
    registrar
        .declare_entity_attributes(
            path,
            RAIDER_ENTITY_TEMPLATE,
            vec![(
                entity_mobs::spawn::ATTR_MOB_ATTACK_DAMAGE.to_owned(),
                entity_mobs::constants::MOB_ATTACK_DAMAGE_DEFAULT.v(),
            )],
        )
        .unwrap_or_else(|error| panic!("the attribute set of `{path}`: {error:?}"));
}
```

| Argument | Valeur | Où c'est mesuré |
|---|---|---|
| `path` | `RAIDER_ENTITY_TYPES`, 36 ids **complets** `minecolonies:<path>` (`src/lib.rs:156-193`) | `ls data/minecolonies/horizon/entity_type/*.json` : 36 fichiers + `citizen.json`, et `diff` contre la liste écrite = **identiques**, même tri |
| `template` | `RAIDER_ENTITY_TEMPLATE` = `"minecraft:zombie"` (`:199`) | les **36** fichiers disent `{"template":"minecraft:zombie"}` et rien d'autre (mesuré un par un, pas repris de la consigne) |
| `attributes` | une seule entrée, `("minecolonies:mc_mob_damage", 2.0)` | l'id est `spawn::ATTR_MOB_ATTACK_DAMAGE` et le `2.0` est `constants::MOB_ATTACK_DAMAGE_DEFAULT` (`RaiderMobUtils.java:45`) — les mêmes constantes qu'au §1 |

Le message d'erreur nomme le type (la consigne demandait un `expect` ; `unwrap_or_else(|e|
panic!("… {path}: {e:?}"))` est le même comportement avec un message qui porte l'itération, et
il évite `clippy::expect_fun_call` que `expect(&format!(…))` déclencherait sous `-D warnings`).

**Une seule entrée, et c'est mesuré, pas supposé** : la ligne vient du template
(`entity.rs:225-236`), et les valeurs réelles sont écrites au spawn par
`spawn_raiders`/`attributes` (T1/T3). Ajouter `max_health`, `armor` ou `movement_speed` ici
écraserait le calcul de difficulté de `spawn_stats` par un nombre figé — exactement ce que
`MANQUANT.md` §4 interdit (« ne recopie pas 36 lignes d'attributs »).

## 7.2 La prémisse : **accepté, et la déclaration l'emporte** — pas un doublon refusé

C'était la question qui pouvait tout annuler. Mesure, cinq points :

1. **`with_entity_row` ne refuse rien d'existant.** Il prend la ligne du `template`, applique les
   surcharges et **insère** :
   `defaults.insert(entity.to_owned(), Arc::from(bases))`
   (`/workspace/horizon/crates/horizon-world/src/attributes/entity.rs:344-362`, `:219-237`).
   Une entité qui a déjà une ligne est **remplacée**, silencieusement.
2. **`EntityRowError` n'a pas de variant `Duplicate`** : `UnknownAttribute`, `UnknownTemplate`,
   `UnknownEntity` (`:92-96`). Il n'y a donc aucun chemin de refus pour ce cas.
3. **Côté contenu non plus.** La racine de contenu **saute** un type qui a déjà une ligne
   (`if rows.contains_key(&t.id) { continue; }`,
   `/workspace/horizon/crates/horizon-client/src/mod_content.rs:1015-1018`) : elle ne se bat pas
   pour la ligne.
4. **Le seul `Duplicate` du SDK est intra-mod** : `declare_entity_attributes` refuse un id que
   **ce même registrar** a déjà déclaré
   (`.horizon/sdk/api/crates/horizon-mod-api/src/parts/entity_attributes.rs:147-149`, variant
   documenté `entity/types.rs:18-19` « Another declaration already covers the entity type »).
   Je déclare chaque id **une fois**, donc il ne se déclenche pas.
5. **L'ordre fait gagner la déclaration.** Dans `resource_load.rs` : les types d'attributs des mods
   (`:355-359`), les bornes (`:362-366`), **puis** les lignes des mods (`:372-385`), puis les
   ajouts (`:389-395`). Les lignes de contenu, elles, sont déjà dans le catalogue que
   `MotionResources::load` vient de lire (`:349-350`, via l'overlay `entity-types.json` de
   `mod_content.rs:1000-1031`).

**Conclusion : accepté.** Et comme la déclaration repart de la ligne du **template**, elle
remplacerait une éventuelle surcharge `attributes:` du fichier de contenu — vérifié : **aucun des
36 fichiers n'en a** (ils ne portent que `template`), donc rien n'est perdu. C'est ce qui rend la
voie du code sans danger ici ; sur `citizen.json`, qui **a** un bloc `attributes`
(`max_health: 20.0`, `movement_speed: 0.25`), la même déclaration l'effacerait — je n'ai donc rien
déclaré pour `citizen`.

## 7.3 Le fait neuf qui rend la voie du contenu **impossible**, pas seulement inutile

La consigne laissait entendre qu'on pouvait peut-être écrire l'attribut dans les 36 fichiers. Ce
n'est pas possible : `mod_entity_row` refuse un attribut qui n'est pas déjà celui du template,
avec le commentaire qui dit pourquoi —

```rust
// Refused rather than added: the mob reads the template's class attributes.
let Some(base) = attributes.get_mut(id) else {
    return Err(format!("{}: attribute {id} is not one of {}'s", t.id, t.template));
};
```
(`/workspace/horizon/crates/horizon-client/src/mod_content/entity_sounds.rs:17-26`)

`minecolonies:mc_mob_damage` n'est pas un attribut de `minecraft:zombie`, donc un
`"attributes": {"minecolonies:mc_mob_damage": 2.0}` dans un des 36 fichiers **casserait la racine
de contenu**. La déclaration en code n'est pas un contournement : c'est la seule voie, et c'est
celle de Java (`EntityAttributeCreationEvent`, `core/MineColonies.java:222-258`).

## 7.4 Ce que j'ai vérifié moi-même

- Les **36** fichiers : noms, et contenu (`{"template":"minecraft:zombie"}`, aucun `attributes`).
- `diff` entre la liste écrite dans `src/lib.rs` et `ls` : **identiques, 36 des deux côtés**.
- Les 36 chemins de `entity_mobs::types::KINDS` sont les mêmes 36 (`| sort | nl` des deux côtés) :
  la table du lot raids et le dossier de contenu ne divergent pas aujourd'hui.
- La signature : `declare_entity_attributes(&mut self, path: &str, template: &str,
  attributes: Vec<(String, f64)>) -> Result<(), EntityAttributeError>`
  (`.horizon/sdk/api/crates/horizon-mod-vocab/src/parts/entity_attributes.rs:63-68`), et
  `EntityAttributeError` dérive `Debug` (`entity/types.rs:7-20`) — donc `{error:?}` compile.
- Le contrat de la référence d'attribut : `check_attribute_set` ne qualifie pas les noms et ne
  vérifie que la finitude et les doublons `horizon-mod-api/src/parts/entity_attributes.rs:200-216`),
  d'où l'id **complet** dans la liste.
- Que l'attribut est dans le catalogue avant les lignes (`resource_load.rs:355-359` puis `:372`) :
  sinon `with_bases` rendrait `UnknownAttribute` (`entity.rs:355-360`).

## 7.5 Ce que j'ai ajouté d'autre, et pourquoi c'est discutable

La consigne demandait « une slice de `&str` des 36 ids ». Elle **duplique**
`entity_mobs::types::KINDS`, qui porte déjà les 36 chemins. J'ai suivi la consigne (la slice est
là, `src/lib.rs:156-193`) **et** ajouté un test dans `lib.rs`
(**`register_tests::the_thirty_six_declared_ids_are_the_raider_table`, `:360-384`**) qui compare les
deux tables triées et exige 36 des deux côtés : si un type est ajouté d'un seul côté, le test
tombe. Sans ce test, la slice serait une deuxième source de vérité silencieuse.

**La forme sans duplication, si l'orchestrateur la préfère** (une ligne, et le test devient
inutile) :

```rust
for kind in entity_mobs::types::KINDS {
    let path = format!("{}:{}", entity_mobs::types::NAMESPACE, kind.path);
    registrar.declare_entity_attributes(&path, RAIDER_ENTITY_TEMPLATE, …)
}
```

Elle perd la traçabilité vers le dossier `entity_type/` que la consigne voulait garder ; d'où mon
choix de garder la slice + le test.

## 7.6 Le seul point de compilation que j'ai, et il était rouge

L'orchestrateur a lancé `cargo test --lib` : **deux `E0433`**, dans mon test —

```
error[E0433]: cannot find module or crate `entity_mobs` in this scope
  src/lib.rs:370:21  (entity_mobs::types::KINDS)
  src/lib.rs:376:42  (entity_mobs::types::NAMESPACE)
```

**C'était une vraie faute de ma part, pas une bizarrerie du compilateur.** Dans `mod
register_tests`, un chemin qui commence par un nom nu ne part pas de la racine du crate : il
cherche un item en portée, et `entity_mobs` n'y est pas (seul `super::`/`crate::` l'amène). Le
même chemin marche dans `register`, et c'est ce qui m'a trompé : `register` est **à la racine**
(`impl Hooks for Mod`), où les modules du crate sont en portée — c'est pour ça que
`hut::TYPE_ID`, `citizen::join` et `entity_mobs::spawn::finalize` y compilent sans `crate::`.

Corrigé aux deux endroits, `crate::entity_mobs::types::{KINDS, NAMESPACE}` (`src/lib.rs:370`,
`:376`). Rien d'autre n'a bougé.

**Ce que ça prouve, et ce que ça ne prouve pas.** Ça prouve que le reste du fichier passe les
phases qui précèdent la résolution de noms sur ces lignes, et que le compilateur est allé jusqu'à
mon module de test — donc `RAIDER_ENTITY_TYPES`, `RAIDER_ENTITY_TEMPLATE` et la boucle de
`register` ont été acceptés à la compilation de mon côté. Ça ne prouve **pas** que tout est vert :
un `cargo test --lib` complet restait à faire, et il peut encore rester des erreurs ailleurs
(dans mes ajouts ou dans ceux d'un autre agent).

## 7.7 Ce que je n'ai toujours pas pu vérifier

1. **Aucune compilation de ma part** (même consigne, même conflit qu'au §4.1 ; pas de `rustc` ici).
   Le test du §7.5 n'a donc jamais tourné chez moi : il a été **refusé par ton build** (§7.6),
   corrigé, et redemandé.
2. **Que le raider apparaisse vraiment.** La chaîne est : le type a l'attribut (§7) → `adopt`
   écrit les 5 bases (`spawn.rs::attributes`) → il ne reste que les refus du monde (niveau, event,
   position). Je n'ai pas de serveur ici ; c'est à mesurer par l'orchestrateur.
3. **Le coût en tick** : nul. Ces 36 déclarations sont à l'enregistrement ; `declare_attribute` et
   `declare_entity_attributes` ne sont pas des hooks (aucun effet de tick, contrairement à
   `finalize_spawn` du §2).


