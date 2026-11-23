# Rapport — `src/building_settings_api`

Porté depuis `api/colony/buildings/modules/settings/` (**10 fichiers, 495 lignes**) et,
parce que les valeurs n'y sont pas, depuis `core/colony/buildings/modules/settings/`
(**14 fichiers, 2 221 lignes**), `core/colony/buildings/modules/SettingsModule.java`
(121) et `moduleviews/SettingsModuleView.java` (135).

## Ce qui est livré

| Fichier | Question | Lignes |
| --- | --- | --- |
| `mod.rs` | les refus nommés, et les trois prémisses corrigées | 175 |
| `value.rs` | ce qu'un réglage tient, son défaut, et les règles de Java | 940 |
| `page.rs` | les 21 pages et leurs 61 déclarations | 375 |
| `module.rs` | une page comme valeur : lecture, écriture, sauvegarde, pose sur un bâtiment | 682 |
| `MANQUANT.md` | ce qui manque et ce que ça coûte | 88 |

**30 tests** (`mod` 1, `value` 11, `page` 6, `module` 12), pas un `unwrap()` sur une
donnée venue d'un fichier, et chaque règle cite son `fichier.java:ligne`.

## Trois prémisses de la consigne qui ne tiennent pas

1. **« les bornes »** — il n'y en a aucune sur un nombre. `IntSetting` est un champ
   texte qui parse (`IntSetting.java:84-101`) et aucun `IIntSettingFactory` ne porte
   d'intervalle. Les seules bornes réelles de cette API sont un **indice de liste**
   (`StringSetting.java:164-167`), le **filtre de bloc** (`BlockSetting.java:129-142`)
   et le **parse** lui-même (vide → `0`, illisible → rien, `IntSetting.java:87-100`).
   Le port n'invente donc ni `min` ni `max` : `Refusal` n'a pas de `OutOfRange`.
2. **« 25 clés de réglage »** (`colony_buildings/MANQUANT.md:46`) — il y en a **36**,
   pour **61 déclarations** sur 21 pages. La liste de ce MANQUANT s'arrête à l'hôtel de
   ville et oublie les cinq clés des gardes (déclarées dans
   `AbstractBuildingGuards.java:68-77`, pas dans un fichier de bâtiment), celle de
   l'apiculteur, celle du travailleur du Nether, les deux du berger, l'intervalle de
   l'écurie, la taverne et `producedirt`. Le compte ici est mesuré, et un test le tient.
3. **« le défaut »** — il n'appartient pas à la clé. `warehousemin` démarre à `16` chez
   le composteur (`BuildingModules.java:119`) et à `0` chez la fonderie (`:364`) ;
   `fillblock` à `minecraft:dirt` chez le constructeur (`:439`) et à
   `minecraft:cobblestone` chez le mineur (`:502`). Une table indexée par identifiant
   seul aurait forcément tort pour un des deux bâtiments : `Decl` est donc **par page**.

## Raccordements (ce qui n'est pas dupliqué)

| Ce qui existait | Ce qui s'y raccorde |
| --- | --- |
| `building::{Building, Module, Refusal}` | `Settings::attach` pose le module sous la bonne clé ; le refus d'un doublon est celui de `building` (`ModuleDuplicate`) |
| `colony_buildings::ModuleKey` | `PAGES` couvre **exactement** les 21 clés de `is_settings()`, et un test vérifie les deux sens + qu'un hut du catalogue porte chaque page |
| `colony_requests::Token` | le jeton d'un réglage de recette est ce `Token` (128 bits), et `from_halves`/`msb`/`lsb` servent au format `{NBT_MSB, NBT_LSB}` de `AbstractTokenFactory` |
| `network::common` | les onze codecs NBT du crate (`text`, `int`, `long`, `boolean`, `nested`, `records`, `*_of`) — pas une sixième copie |
| `network::buildings::TriggerSetting` | transporte déjà la valeur en octets ; c'est le point de jonction du côté client (`MANQUANT.md` §3) |

## Deux défauts de Java qui deviennent des refus

- `StringSetting.set` stocke `index = -1` quand le nom est absent
  (`StringSetting.java:193-196`) et `getValue` lève à la lecture suivante (`:73-75`) →
  `Refusal::NotAChoice`.
- `StringSetting.trigger` remet `currentIndex = 0` quand aucun indice n'est autorisé,
  **même si 0 est refusé**, avec une ligne de log (`:157-161`) →
  `Refusal::NoAllowedChoice`, et l'indice ne bouge pas.

Les deux sont documentés dans le code, pas contournés en silence.

## Une règle de Java qu'on ne devine pas : les noms déclarés gagnent

`SettingsModule.deserializeNBT` appelle `setting.updateSetting(settings.get(settingsKey))`
(`:67-73`) — c'est-à-dire **sur le réglage lu, avec le réglage déclaré en argument**. Et
`StringSetting.updateSetting` fait `this.settings.clear(); addAll(autre.settings)`
(`:169-181`) : la liste **déclarée** remplace donc celle de la sauvegarde, et seul
l'indice est repris, raboté s'il dépasse. Une sauvegarde écrite par une autre version ne
peut pas réimposer ses noms. `Settings::apply_one` fait exactement ça, et un test le
tient avec une sauvegarde à noms étrangers.

## Ce qui n'est pas porté

Voir `MANQUANT.md` : le module n'a pas de charge utile dans `building::Module` (§1,
la vraie gêne), les noms du mode constructeur viennent de Structurize (§2), le flux
client n'est pas décodé (§3), `isActive` n'est pas calculable ici (§4), le filtre de
bloc et la liste de recettes demandent le jeu (§5, §6).

## Sur la taille demandée (400–650 lignes)

**Le module fait 2 172 lignes de Rust** (dont 30 tests, soit ~640). Je dépasse la cible
et je préfère le dire que rogner le contrat :

- les 495 lignes d'API ne contiennent **aucune valeur** : les types, les défauts et les
  règles vivent dans `core/`, 2 221 lignes pour ce même sujet ;
- la table des 61 déclarations (`page.rs`) est le complément que
  `colony_buildings/MANQUANT.md:46` réclame explicitement, elle pèse 190 lignes ;
- 30 tests sur 5 formes de valeur, 21 pages et un format de sauvegarde à trois niveaux
  d'imbrication ne descendent pas sous ~600 lignes sans perdre des cas.

Si la taille est un critère de revue, la découpe naturelle est `page.rs` (données
pures, aucun import de `building` ni de `network`) : il partirait en PR séparée sans
toucher au reste.

## Ce que je n'ai pas pu vérifier

Aucune compilation n'a été lancée (règle 2). Tout est vérifié par lecture : signatures
de `network::common`, variantes de `ModuleKey`, `Tag::compound`, `Token::from_halves`,
`Module::new`/`attach_module`, et les défauts de chaque page comparés ligne à ligne avec
`BuildingModules.java`. Une relecture statique par un second agent a confirmé les
signatures et trouvé un vrai écart de fidélité — la règle « les noms déclarés gagnent »
ci-dessus — corrigé et tenu par un test. Reste non prouvé faute de compilateur : la
coercition `&[&str; N] → &[&str]` d'un `static` dans l'initialiseur de `PAGES` (les neuf
tableaux de noms sont eux-mêmes `static`, donc aucune promotion n'est nécessaire pour
eux). Si le build signale autre chose, ce sera là.
