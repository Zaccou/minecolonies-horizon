# Rapport — fabriques de réglages de bâtiment

Source portée : `/workspace/minecolonies-src/src/main/java/com/minecolonies/api/colony/buildings/modules/settings/`
(**10 fichiers, 495 lignes**, mesuré) et les 13 implémentations de
`core/colony/buildings/modules/settings/SettingsFactories.java` (**671 lignes**).
Livré dans `src/settings_factories/` : `mod.rs` (refus nommés), `family.rs` (les cinq
fabriques), `key.rs` (`ISettingKey`), `view.rs` (`ISettingsModuleView`), ce rapport et
`MANQUANT.md`. **25 tests.**

## Ce qui existait déjà, et ce que j'ai évité de dupliquer

`src/building_settings_api` porte déjà la moitié « valeur » du paquet, et son
`mod.rs` cite les 10 fichiers. Concrètement :

| Fichier Java | Où il vit | Sous quelle forme |
| --- | --- | --- |
| `ISetting.java` (186) | `building_settings_api::Value` | `getValue`/`copyValue`/`trigger`/`isActive`/`shouldHideWhenInactive` ; la moitié GUI (`getLayoutItem`, `setupHandler`, `render`) n'est pas portable |
| `ISettingKey.java` (21) | **`settings_factories::SettingKey`** (neuf) | la classe faisait déjà moitié de clé (`page::Decl.kind`), mais aucun type ne portait `(classe, id)` ensemble |
| `IStringSetting.java` (39) | `Value::Choice` | `choice`, `choices`, `set_choice`, `cycle`, `adopt_choices` |
| `ICraftingSetting.java` (47) | `Value::Recipe` | `recipe_token`, `set_recipe` ; les getters `IRecipeStorage`/`ItemStack` manquent (`MANQUANT.md` §3) |
| `ISettingsModuleView.java` (12) | **`settings_factories::view`** (neuf) | trois fonctions sur `Settings`, pas un second conteneur |
| les 5 `I*SettingFactory.java` | **`settings_factories::Family`** (neuf) | la porte d'entrée : arité, `instanceof`, défauts |
| les 13 `getFactoryOutputType` | **`settings_factories::TABLE`** (neuf) | classe → famille → classe produite → ligne |

## Prémisse fausse, mesurée

La mission dit « seules 2 [classes] sont nommées aujourd'hui ». **C'est faux** : les 10
fichiers sont cités un par un dans `building_settings_api` et leurs valeurs sont portées
(13 classes, 36 clés, 61 déclarations dans `page.rs`). Ce qui manquait réellement n'est
pas une classe mais une **direction** : le paquet `api` décrit ce qu'un réglage **est**,
les fabriques décrivent ce qu'une fabrique **accepte**. D'où le contenu livré : la porte
(`Family::accepts`/`new_instance`), les défauts de constructeur (`seed`), la clé typée, et
les trois règles d'écran de `SettingsModuleView`. Rien de ce qui existait n'a été réécrit.

## La validation, telle que Java la fait

Cinq clauses, recopiées mot pour mot (elles partent dans le log d'un auteur de mod) :

1. `context.length < 2` → `IllegalArgumentException("Unsupported context - Not correct
   number of parameters. Only 2 are allowed!")` — quatre fichiers ;
2. le cinquième dit `"… Only 2 is allowed!"` (`IStringSettingFactory.java:22`), et c'est
   la seule différence de texte entre les cinq ;
3. `context[0]`/`context[1]` doivent être du type de la fabrique
   (`Boolean`, `Integer`, `BlockItem`, `IToken<?>` puis `String`) ;
4. **la fabrique de listes ne teste rien** : elle caste brut
   (`(String[]) context[0]`, `(Integer) context[1]`, `:25-26`), donc un type faux y lève
   une `ClassCastException`, pas une `IllegalArgumentException`. Le port garde les deux
   exceptions séparées (`Refusal::WrongArgument` / `Refusal::UncheckedCast`) ;
5. **l'arité est `< 2`, pas `!= 2`** : un troisième argument est ignoré alors que le
   message affirme « Only 2 ». Un test le tient.

Deux défauts de nommage/de comportement relevés en chemin :

- Les interfaces nomment leurs paramètres `def` et `current`
  (`IBoolSettingFactory.java:32-34`) et les implémentations les nomment `value` et `def`
  (`SettingsFactories.java:100`) : position 0 devient la **valeur** et position 1 le
  **défaut**, ce que confirme le chemin `deserialize` (`:56`). Les noms des interfaces sont
  l'exception, les positions sont la règle ; c'est écrit dans `family.rs` et testé.
- `BlockSettingFactory.deserialize` caste le retour de `ForgeRegistries.ITEMS.getValue(…)`
  (`SettingsFactories.java:267-268`) : un identifiant inconnu donne
  `new BlockSetting(null, null)`, qui explose
  au premier rendu. Le port refuse un identifiant vide au lieu de stocker un bloc nul
  (`MANQUANT.md` §1).

## Ce que la mesure dit de la porte variadique

`grep` sur tout `minecolonies-src` : les cinq fabriques ne sont appelées que depuis leurs
propres `deserialize`, avec la surcharge concrète (`SettingsFactories.java:56`, `:80`,
`:162`, `:187`, `:269`, `:285`, `:331`, `:345`, `:638`, `:662`). Aucun appelant ne passe
par `StandardFactoryController.getNewInstance(TypeToken, FactoryVoidInput.INSTANCE, …)`
(`StandardFactoryController.java:349-357`) pour un réglage, et le seul chemin qui fournit
un `FactoryVoidInput` — `getNewInstance(TypeToken)` (`:360-362`) — n'apporte **aucun
contexte**, donc tombe droit sur la clause d'arité. **La validation portée est donc le
contrat déclaré**, pas le chemin qu'un fichier de sauvegarde emprunte : celui-là est déjà
tenu par `value::from_data`. C'est dit en tête de `mod.rs`, pas contourné.

## Trois choses non portées, nommées dans `MANQUANT.md`

`Settings` est une carte fermée : `merge` ne peut ni **ajouter** la clé que Java ajoute
(`SettingsModuleView.java:52`) ni **retirer** celle qu'il retire (`:61`) — il les rapporte.
Le codec `FriendlyByteBuf` de `IFactory` n'a pas d'hôte. `isActive` demande une recherche,
un registre de mods ou un module de crafting absents.

## Vérification

**Aucun build lancé**, comme la consigne de cette mission l'exige (l'orchestrateur
compile). Seul outil exécuté côté hôte : `rustfmt --emit stdout` sur les quatre fichiers,
qui **les parse sans compiler** — les quatre rendent le code 0, donc pas d'erreur de
syntaxe. Ce n'est pas une vérification de types : le module reste **non validé par
`rustc`** à la remise de ce rapport.

Tout ce que le code appelle a été relu avant d'être écrit, et n'est que du public existant :
`Settings::{of, entries, entry, value, set, toggle, cycle, flag, number}`,
`Entry::{kind, id, initial}`, `Value::{toggle, set_choice, cycle, adopt_choices, choice,
choices, shape}`, `SettingKind::{ALL, shape, hides_when_inactive, serialisation_id}`,
`page_of`, `Page::decl`, `ModuleKey::{GuardSettings, FarmerSettings, CrusherSettings}`,
`Token::new`. Le point de raccord qui a coûté un aller-retour : `Settings::{set, toggle,
cycle}` répondent avec `building_settings_api::Refusal`, pas avec celui de ce module —
d'où `Refusal::FromValue`, qui **délègue** le nom au lieu de recopier les variantes.
Un `cargo test -p ported-minecolonies settings_factories` reste à passer.

Mesure des lignes : `mod.rs` 282, `family.rs` 603, `key.rs` 225, `view.rs` 432 — soit
**1542 lignes dont 668 de tests** (25 `#[test]`). La cible de 450-650 lignes est dépassée
de 224 lignes de code utile (874) : le plancher de 25 tests en coûte 668 à lui seul, et
chaque règle porte sa citation Java en commentaire. Si le budget de lignes primait sur le
nombre de tests, les candidats à la coupe sont les deux tests de la table
(`the_thirteen_classes…`, `the_five_families…`) et les doc-commentaires de `view.rs`.
