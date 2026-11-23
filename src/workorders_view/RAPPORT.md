# Rapport — `src/workorders_view`

La vue des ordres de travail : **quels ordres un joueur voit, dans quel ordre, avec quel
état, et ce qui les masque**.

Source Java : `core/colony/workorders/view/` — 5 fichiers, 493 lignes
(`AbstractWorkOrderView` 312, `WorkOrderBuildingView` 81, `WorkOrderDecorationView` 42,
`WorkOrderPlantationFieldView` 36, `WorkOrderMinerView` 22) — plus les deux fenêtres qui
les consomment (`WorkOrderModuleWindow.java`, `WindowInfoPage.java:171-296`), le
comparateur (`IWorkOrder.java:19-24`) et les libellés
(`TranslationConstants.java:428-438`, `:832-838`, `lang/manual_en_us.json`).

État : **vert** — `cargo test --lib workorders_view` → `test result: ok. 32 passed;
0 failed` (copie isolée `HEAD` + ce module, sous le verrou `flock`).

## Les fichiers

| Fichier | Lignes | dont code | dont tests | Tests | Question |
| --- | --- | --- | --- | --- | --- |
| `mod.rs` | 172 | 77 | 95 | 2 | le module, ses renvois, et deux tests de bout en bout |
| `view.rs` | 480 | 333 | 147 | 8 | ce qu'un ordre porte côté client, et quelle cabane l'affiche |
| `order.rs` | 606 | 334 | 272 | 11 | l'ordre, les groupes, les deux filtres, la ligne, les deux flèches |
| `labels.rs` | 513 | 284 | 229 | 11 | chaque libellé par clé de lang, et le rendu `%s`/`%d` |
| **total Rust** | **1 771** | 1 028 | 743 | **32** | |
| `MANQUANT.md` | 108 | — | — | — | ce que la tranche ne fait pas, avec les lignes Java |

79 citations `fichier.java:ligne` sur 42 fichiers Java distincts. Aucun `unwrap()` hors
des tests. Aucune API inventée : tout ce qui manque est dans `MANQUANT.md`.

## Ce qui est couvert

**Le modèle d'une vue.** Les 17 champs d'`AbstractWorkOrderView`, dans l'ordre où
`deserialize` les lit (`:285-301`), qui est l'ordre où le serveur les écrit
(`AbstractWorkOrder.java:752-771`, nom de mapping en tête). Les quatre classes concrètes
en une ([`KindData`]) parce qu'elles ne diffèrent que par trois chaînes. Testé : le
préfixe de pack retiré par un `replaceAll` **global** (pas un `strip_prefix`), `getFileName`
(segments, `\` contre `/`, `.blueprint` multiple), `setID` qui **ne fait rien** (le corps
de Java est vide), `isClaimed` où l'origine vaut « personne ».

**La règle de portée.** `canBuildIgnoringDistance` : niveau ≥ cible, ou niveau maximum,
ou la cabane est sur l'ordre. Vérifiée **contre** `manager_08::work::can_build_ignoring_distance`
(le jumeau serveur, `WorkOrderBuilding.java:175-182`) sur une matrice 7 niveaux ×
2 positions : les deux ne peuvent pas diverger sans qu'un test tombe.

**Le tri.** Priorité décroissante puis id croissant (`IWorkOrder.java:19-24`), vérifié
contre `colony::ordre::compare`, puis **par groupe** pour la liste de la cabane
(courant, réclamé ici, disponible).

**Les deux filtres, qui répondent à deux questions différentes.** Cabane :
`shouldShowIn` + portée + (manuel : non réclamé ou réclamé ici ; auto : réclamé ici
seulement). Hôtel de ville : `shouldShowIn` et **rien d'autre** — ni portée, ni
réclamation. Testé : le même jeu d'ordres donne deux ensembles différents, et le groupe
« disponible » est **inatteignable en mode automatique**.

**La ligne.** Contour vert de l'ordre courant, nom, distance, message de refus, libellé du
bouton. Testé : les trois refus s'écrasent dans l'ordre de Java (le dernier qui échoue
gagne), et **`setEnabled(false)` n'est appliqué que dans la branche `Assign`** — une ligne
« Cancel » garde un bouton actif même avec un refus.

**Les libellés.** Les 10 clés et leurs 6 formats (avec le `\n` de `Upgrading %s\n%d > %d`),
les quatre `getDisplayName` qui **ne s'accordent pas** (un champ de plantation n'a pas de
branche `UPGRADE`, une mine n'a aucun préfixe), le nom littéral contre la clé, le parent
« parent / enfant », le rendu `%s`/`%d`/`%%`/`%n` avec ses quatre refus nommés, la
distance de Manhattan, et le passage sur une ligne de l'hôtel de ville
(`replace("\n", ": ")`).

**Les deux flèches de priorité.** `précédent + 1` et `suivant − 1`, avec les deux bouts
refusés par un nom.

## Ce qui n'est pas couvert

1. **Le dessin.** Le SDK n'a aucun widget de liste (`client/widgets.rs` : un bouton, un
   champ de texte). Aucune des six panes d'une ligne n'est peinte.
2. **Le blueprint de l'ordre** (`loadBlueprint`, `setRotationMirror`, `:151-165`,
   `:209-229`) et la colonie attachée à la vue (`getColony`/`setColony`, `:180-190`) : les
   vues arrivent en `&[View]`, la liste est une fonction pure de ses entrées.
3. **Le codec du paquet.** L'ordre des 20 champs et le dispatch par nom de mapping sont
   portés (vérifiés entre writer et reader) ; le codage `FriendlyByteBuf` ne l'est pas —
   il n'est pas dans l'arbre, l'inventer serait de l'API fictive.
4. **Le nom du builder qui réclame** un ordre, sur la ligne de l'hôtel de ville
   (`WindowInfoPage.java:281-293`) : il demande la colonie.
5. **Les quatre actions** (assigner, annuler, monter, descendre) ne sont pas envoyées :
   `reprioritised` dit quelle priorité poster, personne ne poste.

## Manques d'API

Détaillés dans `MANQUANT.md`, avec ce que j'aurais écrit et le coût :

- **widget de liste** (+ texte de ligne, bouton par ligne, couleur de contour) — sans lui,
  la vue ne s'affiche pas ;
- **blueprint côté client** — sans lui, pas d'empreinte du bâtiment ;
- **accès au codec `FriendlyByteBuf`** — sans lui, la vue ne peut pas naître d'un paquet ;
- **la colonie dans la vue** — sans elle, l'appelant assemble la liste.

Le pont `ai::OrderKind` → `colony::ordre::WorkType` est fourni par `view::work_type_of`
(le port tient l'unique `WorkOrderType` de Java sous trois énumérations ; je n'en ai pas
ajouté une quatrième).

## Quatre choses que la source dit et qu'un lecteur ne devine pas

1. **Un ordre de mine n'est listé nulle part** : `WorkOrderMinerView.shouldShowIn` répond
   `false` toujours (`:17-21`), et les deux seuls appelants filtrent avec exactement ça.
2. **Un champ de plantation n'a pas de libellé `UPGRADE`** (`:22-28` : trois branches et
   un `default`), là où la décoration en a quatre.
3. **La flèche « bas » de l'hôtel de ville est fausse** : garde `i <= size` puis
   `get(i + 1)` (`:206-208`). Ce qui protège le joueur n'est pas la garde mais le bouton
   masqué sur la dernière ligne (`:270-273`).
4. **`getDistance2D` n'est pas une distance** : `|dx| + |dz|`, hauteur ignorée
   (`BlockPosUtil.java:423-429`).

Et une conséquence que le test a imposée : **avec toutes les priorités à égalité,
« monter » ne déplace pas d'une place** — la valeur écrite est `voisin + 1`, donc la ligne
passe au-dessus de toutes celles à égalité. Java, pas un arrondi.

## Ce que j'ai corrigé après le premier passage du veilleur

- Deux littéraux de chaîne posés côte à côte dans un message d'assertion (mon `replace`
  automatique avait coupé la ligne) : Rust exige un seul littéral.
- Deux attentes de test fausses, tranchées **contre le Java**, pas en réécrivant le Java :
  la portée et le filtre sont deux questions distinctes (un test les confondait), et
  l'ordre attendu après « monter » sur trois priorités égales était `[1,3,2]` au lieu de
  `[3,1,2]` — c'est le Java qui a raison, et le test le dit maintenant explicitement.
