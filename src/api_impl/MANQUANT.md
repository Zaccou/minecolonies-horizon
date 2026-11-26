# Ce qui manque à l'assembleur racine

> **Trois fichiers voisins, écrits le 23/11/2026, répondent à une autre question que celle-ci.**
> `API_MANQUANT.md` est la liste **dédupliquée** de tout ce que les 145 `MANQUANT.md` du dépôt
> réclament à Horizon (48 manques distincts, 11 familles réfutées après vérification contre le SDK
> épinglé). `FUSION.md` donne les doublons et la traduction Java → Horizon. `BROUILLON_ISSUE_API.md`
> est le brouillon d'issue amont (en anglais, non publié). Ce fichier-ci reste ce qu'il était :
> les cinq manques **de l'assembleur racine** (`src/api_impl/`).


Cinq entrées. Chacune : ce que je voulais faire, l'API ou le type qui n'existe pas, et le
repli tenu dans le code. Rien de fictif n'a été écrit à la place.

**Deux entrées ont disparu de la version précédente, et c'est une correction.** J'y disais que
`IPathNavigateRegistry` n'était porté nulle part et que `crate::rs_factory` /
`crate::rs_management` étaient des placeholders vides. Faux depuis HEAD : `crate::registries`
(`path_navigation.rs`, 867 lignes) porte le registre de navigation, et les deux modules de
fabrique sont commités (2 953 et 2 809 lignes). La table des slots les nomme désormais, et
`api::modules_the_table_names_exist` les compile.

## M-1 — `IMobAIRegistry` demande une fermeture sur une entité vivante

`getMobAIRegistry()` (`IMinecoloniesAPI.java:46`, champ `:56`, getter `:99-104`) rend un
registre de producteurs de tâches : `registerNewAiTaskForMobs(int priority,
Function<AbstractEntityMinecoloniesMonster, Goal> producer, Predicate<…> apply)`
(`api/entity/mobs/registry/IMobAIRegistry.java:44-49`), plus deux variantes
`registerNewStateAI` (`:55-58`) et `registerNewAiTargetTaskForMobs` (`:77-82`).

Ce qu'il faudrait : un type « producteur de but pour un mob » qui puisse traverser une
frontière wasm. Un `Goal` est un objet de comportement lié à une entité du monde et à son
navigateur ; il n'est pas sérialisable, et un mod wasm n'a pas la main sur l'entité.

Repli tenu : la ligne du slot dit `Missing` et nomme cette section. Ce qui est porté des mobs
est la **déclaration** de chaque type (`crate::entity_mobs_api`, 36 types, attributs, boîte,
butin), pas le registre de tâches.

## M-2 — `getConfig()` rend une arborescence de configuration Forge

`CommonMinecoloniesAPIImpl.java:170-174` délègue à `MineColonies.getConfig()`
(`core/MineColonies.java:291`), qui rend l'objet de configuration Forge : `server.pvp_mode`,
`server.maxColonySize`, `server.researchResetCost`, etc., chacun un `ForgeConfigSpec.ConfigValue`.

Ce qu'il faudrait : un port de `Configuration` et de ses deux centaines de clés. Le port n'en a
aucun, et deux modules lisent déjà leurs valeurs **en paramètre** plutôt qu'en configuration
(`crate::manager::proximity` prend les rayons en argument, `crate::research::gate` ne price pas
le coût de réinitialisation — `src/research/mod.rs`). Chiffrer une valeur par défaut ici serait
inventer une configuration.

Repli tenu : `Missing`, section M-2. Un appelant qui a besoin d'une valeur de configuration la
reçoit en argument de la fonction qui l'utilise.

## M-3 — `InteractionValidatorRegistry` : ~40 prédicats sur un citoyen vivant

`InteractionValidatorInitializer.init()` (376 lignes) est appelé par le constructeur du mod
**avant** `setApiInstance` (`core/MineColonies.java:170`), et enregistre une quarantaine de
prédicats (`InteractionValidatorRegistry.registerStandardPredicate`) : « pas de carburant dans
la hutte du forgeron » (`:52-55`), « nourriture crue dans l'inventaire » (`:56-58`), « pas de
tapis dans l'école » (`:177-179`), etc.

Ce qu'il faudrait : une représentation de « ce dont un citoyen se plaint », qui dépend de son
bâtiment de travail, de son inventaire et de ses modules. Les gestionnaires d'interaction sont
portés (`crate::colony_modules::interaction`, `crate::manager_03::interaction` : les sept clés
et `createFrom`), mais **pas les prédicats** — aucun module ne cite ce fichier autrement que
par une ligne commentée (`src/citizens/happiness/mod.rs:130`, `src/ai_work_06/mod.rs:17`).

Repli tenu : le slot `getInteractionResponseHandlerDataManager` renvoie vers
`crate::colony_modules` (ce qui est porté) ; l'initialiseur, lui, n'est pas un slot du tout et
n'apparaît pas dans `EXECUTION_ORDER`. `RAPPORT.md` §5 le marque non porté.

## M-4 — il n'y a pas de `IForgeRegistry` : une ligne est une *spécification*

`getBuildingRegistry()` et ses 18 sœurs rendent un `IForgeRegistry<T>` : un objet vivant, avec
`getValue(ResourceLocation)`, `getKeys()`, `getValues()`, un intervalle d'ids
(`.setIDRange(0, Integer.MAX_VALUE - 1)`), `allowModification` et `disableSaving`.

Ce qu'il faudrait : un registre dynamique dans le SDK, où un mod enregistre une entrée à
l'exécution et où deux mods voient la même table. Le SDK n'en a pas : le contenu vit dans des
tables typées **constantes** (`crate::manager_02::GUARDS`, `crate::jobs::kinds`,
`crate::research::EFFECTS`).

Repli tenu : `registries::Registry` porte la **spécification** que Java passe à
`RegistryBuilder` (nom, clé par défaut effective, `disableSaving`, `allowModification`,
intervalle d'ids), et `Api::on_registry_new_registry` valide les 19 noms comme le ferait
`new ResourceLocation(MOD_ID, path)` puis ouvre les slots. Un slot de registre rend donc
`Handle::Registry(&'static Registry)` — la spécification — et non une table mutable. Ce que
cela coûte : un mod tiers ne peut pas *ajouter* une entrée, seulement lire celles du port.

## M-5 — `Identifier` est exporté, son type d'erreur non

`mod_api` re-exporte `mod_vocab::*`, dont la racine générée ne réexporte **que**
`horizon_core::identifier::Identifier`
(`crates/horizon-mod-vocab/generated/mod_api_exports_root.rs:148`). `IdentifierError` — le type
que rendent `Identifier::from_parts` et `Identifier::parse`
(`crates/horizon-core/src/identifier.rs:20-25`) — n'apparaît nulle part dans
`horizon-mod-api`, `horizon-mod-vocab` ni `horizon-mod-runtime` :
`grep -rn IdentifierError` sur ces trois crates ne rend rien.

Ce qu'il faudrait : exporter `IdentifierError` (ou rendre `from_parts` infaillible sur des
`&'static str`). Sans lui, un mod peut appeler `from_parts`, voir qu'il échoue, **lire son
message** (`Display` est implémenté), mais ne peut pas nommer le type dans une variante à lui —
donc pas de `Refusal::BadRegistryName { error: IdentifierError }`.

Repli tenu : la variante porte le message déjà formaté
(`BadRegistryName { name, detail: String }`, `src/api_impl/api.rs`), alloué seulement sur le
chemin d'échec. L'information « namespace invalide » / « chemin invalide » est conservée, et
aucun type n'est inventé. Coût : une `String` au lieu d'un `enum` de deux variantes, donc un
`Refusal` non `Copy`.
