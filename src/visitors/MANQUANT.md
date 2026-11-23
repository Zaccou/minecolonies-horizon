# Ce qui manque aux visiteurs, et ce que chaque manque coûte

Six fichiers, 1 400 lignes de Java lues, 4 classes hors du dossier nommé par la
consigne. Ce qui suit est ce que le port **ne fait pas**, avec la raison mesurée —
pas une liste de souhaits. Quand un manque est un trou du SDK, le fichier du SDK
est cité ; quand c'est un trou du port, c'est un autre dossier qui le comble.

## 1. La fenêtre de recrutement — l'offre n'est pas *montrée*

`RecruitmentInteraction.onWindowOpened` (`:96-129`) remplit une `WindowInteraction`
blockui : le nom, l'énoncé, la ligne de prix, et une `ItemIcon` de 15×15 posée à
`(recruitButton.x + width - 28, y + height - 18)` (`:119-127`). `WindowInteraction`
est une fenêtre construite sur un `ICitizenDataView` ; le SDK a `open_menu`
(`.horizon/sdk/.../host/menus.rs`) et des types de menu, mais **aucun type
« interaction de citoyen »** n'est déclaré dans ce paquet. Ce qui est porté est donc
la *décision* de chaque réponse (`offer::{client_answer, server_answer}`), pas
l'écran.

**Coût.** Le joueur ne peut pas lire son prix dans le jeu : il faut passer par la
commande ou par un autre affichage. Les clés de texte sont là (`offer::{COST_KEY,
NO_ROOM_KEY}`), la géométrie ne l'est pas.

## 2. L'icône et les deux libellés du bouton

Même famille. `cost.count + " " + cost.getHoverName().getString()` (`:115`) et
l'`ItemIcon` demandent un rendu d'item dans un écran. `client_render.rs` et
`draw.rs` existent, mais rien dans le paquet ne déclare une fenêtre où les poser.
Rien n'est écrit : une icône inventée serait pire que pas d'icône.

## 3. Déclencher l'interaction — personne ne la crée

`visitorData.triggerInteraction(new RecruitmentInteraction(...))`
(`TavernBuildingModule.java:184-186`) attache l'énoncé au **record du visiteur**.
`crate::manager_03::interaction` sait déjà *sauver et relire* une option de chat de
type `recruitment` (`Kind::Recruitment`, dont le producteur est nommé
`RecruitmentInteraction`), mais rien dans la crate ne construit ni n'attache une
interaction : `pub fn trigger` n'existe pas, et ce dossier n'a pas le droit de
l'ajouter. Ce qui manque à ce dossier précisément : un `trigger(citizen, kind, key,
priority)`.

**Coût.** Un visiteur généré par le port n'a pas de dialogue : il a un prix, calculé
et testé (`arrival::price`), que personne ne lui demande.

## 4. Les deux lignes de chat au joueur — la clé existe, l'envoi est ailleurs

Les deux avertissements sont modélisés comme des clés
(`offer::{NO_SPACE_KEY, INSUFFICIENT_KEY}`) et `offer::Refusal::key()` dit laquelle
part, `None` pour celle que Java n'envoie pas. L'envoi lui-même est
`player_tell(player, line)` (`players.rs:648`) : **il existe**, et ce dossier ne
l'appelle pas parce que c'est un appel d'hôte et que tout `src/visitors` est pur
(aucune horloge, aucun monde). Aucun `MANQUANT` de SDK ici : c'est l'appelant (le
futur `wire_*` du recrutement) qui appelle.

## 5. La sauvegarde propre du module taverne

`TavernBuildingModule.serializeNBT/deserializeNBT` (`:243-273`) écrit deux clés :
`visitors`, une liste de `{visitor: id}`, et `novisit`, le compte à rebours. Le
port les **modélise** (`tavern::Tavern::{guests, budget}`, `dismissed`,
`admit`) mais ne les lit ni ne les écrit.

**Pourquoi.** `crate::manager_07::nbt` a exactement les cinq lectures nécessaires
(`has`, `compound`, `compounds`, `compound_list`, `int`) et il est **privé**
(`manager_07/mod.rs:77`). Le wide serait une écriture hors de mon dossier ; le
recopier serait la **troisième** copie de ces cinq fonctions dans la crate
(`requests::nbt` et `persistence::nbt` existent déjà et disent le même regret).
`crate::building::nbt` écrit le record du bâtiment, pas les composés de modules.

**Coût.** Un redémarrage remet `noVisitorTime` à 10 000 (`TavernBuildingModule.java:95`)
et oublie la liste des invités. Le premier invité revient donc 8 min 20 s après
chaque chargement, ce qui n'est pas la règle de Java.

## 6. La statistique par bâtiment

`StatsUtil.trackStat(building, NEW_VISITORS, 1)` (`:237`) et
`trackStat(tavern, VISITORS_RECRUITED, 1)` (`:180`) écrivent une statistique **par
bâtiment**, que la fenêtre de la hutte lit. `crate::ui_window_16::stats` compte les
statistiques de **colonie** (`StatisticsManager.increment`), la seconde moitié de
chaque paire. Le port rend la clé (`enlist::{STAT_ENLISTED, STAT_ABSCONDED}`) et
laisse l'écriture par bâtiment à qui possède le record du bâtiment
(`crate::building`).

## 7. La nutrition d'un item n'est pas lisible

`stay::food_value(nutrition, dish, research)` applique la formule de
`FoodUtils.java:92-103`, mais **le SDK n'expose aucune propriété alimentaire d'un
item** : `items.rs` n'a que `max_stack_size` (`:12`), et `player_feed(nutrition,
modifier)` (`players.rs:1024`) en *consomme* une au lieu de la lire. Un appelant ne
peut donc pas répondre aujourd'hui à « combien vaut ce pain ». Les deux autres
entrées de la formule sont disponibles : la recherche par son gestionnaire, et le
`dish` par le type de l'item (`IMinecoloniesFoodItem` — un tag du contenu, pas une
API).

**Coût.** Le modèle de durée est complet et testé ; son carburant ne l'est pas.

## 8. `nextGaussian`, et pourquoi il n'est pas un manque

Aucun appel d'hôte ne rend un nombre aléatoire (`math.rs` n'a que `math_profile`).
Ce dossier ne le regrette pas : les cinq tirages (`arrival::rarity`,
`arrival::price`, `tavern::reschedule`, `tavern::after_death`, `enlist::fate`) sont
**reçus** en argument, comme `data_listeners::recruitment` et
`entity_ai::visitor` l'ont déjà tranché. C'est ce qui rend la probabilité mesurable
par un test au lieu d'être crue — et c'est comme ça qu'on a vu que
`BAD_VISITOR_CHANCE = 2` vaut **3 %** (`enlist`).

## 9. La musique de la taverne

`onPlayerEnterBuilding` (`:108-145`) : au moins **deux** invités assis, la nuit, une
hutte construite, le réglage `playmusic` à vrai, et un silence de
`TWENTY_MINUTES = 20 * 60 * 20` ticks (`:67`) entre deux thèmes. Le port n'en fait
rien : ce n'est ni l'arrivée, ni le prix, ni le séjour, et `PlayMusicAtPosMessage`
est un paquet client (`network_messages`). Cité ici pour que l'absence soit
visible plutôt que silencieuse.

## 10. `getMaxCitizens` — le plafond est une entrée, pas une règle d'ici

`offer::Space` transporte **deux** mesures (`client_limit`, `potential_max`) au lieu
d'en calculer une : `getPotentialMaxCitizens` est `max(1, min(potentialMax,
research, config))` (`CitizenManager.java:509-512`) et `calculateMaxCitizens` somme
les modules de tous les bâtiments (`:424-457`). Ce calcul est déjà
`crate::manager_04::citizens` et `crate::ui_window_16::stats` (`citizen_cap`), et le
refaire ici aurait donné une troisième réponse à « combien d'habitants cette
colonie peut-elle porter ».

## 11. Le dialogue recopié sur le citoyen

`CitizenData.serializeNBT` écrit `chatoptions` (`:1358-1366`) et
`deserializeNBT` les reconstruit (`:1491-1506`), donc un visiteur recruté emporte
**sa propre offre de recrutement** dans la liste de chat du citoyen. Elle est
inerte (les deux moitiés testent `instanceof IVisitorData`, `:137`, `:156`) mais
elle est là. La liste appartient à `manager_03::interaction` ; ce dossier la
documente (`enlist`, en-tête) et ne la nettoie pas — retirer une option de chat
depuis l'extérieur serait une écriture dans un dossier qui n'est pas le mien.

## 12. Deux branches de Java volontairement non reproduites

- `VisitorManager.registerCivilian` teste `data == null` **après** une recherche qui
  vient de répondre non-nul (`:75` puis `:87`) : branche inatteignable, déjà dite par
  `crate::manager_07::visitors`.
- `VisitorCitizen.die` teste `getHomeBuilding() instanceof TavernBuildingModule`
  (`:572`) : un bâtiment n'est jamais un module, donc `setNoVisitorTime` n'est jamais
  appelé par cette ligne. La règle retenue est celle du voisin
  (`home.hasModule(TAVERN_VISITOR)`, `:168`), et `tavern::after_death` n'en porte que
  l'arithmétique, valable quel que soit l'appelant. Déjà nommé par
  `entity::visitor::lifecycle::died` ; redit ici parce que ce dossier en utilise la
  constante.

## 13. Ce que le dossier ne prétend pas être

Ce n'est **pas** une entité vivante : personne ne fait avancer `Tavern::tick`, ne
déclenche le dialogue, ni ne convertit un invité, tant qu'aucun hook ne les appelle.
`entity_tick_pre` est global (`entity_ai/MANQUANT.md`), et le recrutement attend un
`right_click_entity` qui n'existe pas encore dans le câblage de ce port. Ce qui est
livré est la table des décisions, testée, prête à être branchée.
