//! La boîte surlignée temporaire : ce qu'elle porte, combien de temps elle vit, ce
//! qui l'expire, et dans quel ordre on la retire.
//!
//! Java de référence : `core/client/render/worldevent/highlightmanager/TimedBoxRenderData.java`
//! (93 lignes) et les deux endroits qui en fabriquent une
//! (`WindowSupplies.java:186-192`, `WindowHutAllInventory.java:134-145`).
//!
//! # Ce qui était déjà porté, et ce qui manquait
//!
//! **La moitié « gestionnaire » est déjà là et ce fichier ne la refait pas.**
//! `crate::manager_01::highlight` porte `HighlightManager.java:8-132` — les deux
//! clés (groupe, sous-clé), le remplacement d'une sous-clé, l'expiration
//! `start + secondes * 20 < gameTime`, l'ordre `attemptStart` puis
//! `stopRender`-ou-`render`, la disparition du groupe vide — avec 13 tests. Les
//! [`TimedBox`] d'ici s'y branchent par [`TimedBox::add_to`], et les tests de ce
//! fichier traversent le vrai gestionnaire pour le prouver.
//!
//! **Ce qui manquait est la charge utile** : Java n'a qu'**une** classe de boîte et
//! le port n'en avait aucune. Elle porte quatre choses et trois règles de
//! construction :
//!
//! | Ce qu'elle porte | Ligne | Défaut |
//! | --- | --- | --- |
//! | la position (`BlockPos`, un bloc entier) | `:28`, `:43-46` | obligatoire |
//! | des textes, dans l'ordre d'ajout | `:23`, `:79-83` | aucun |
//! | une durée | `:33`, `:70-74` | `null` = infinie |
//! | une couleur ARGB | `:38`, `:88-92` | `0xffffffff` |
//!
//! **La couleur par défaut est un blanc opaque, et l'alpha compte** : `0xffffffff`
//! (`:38`) et `0x80FF0000` pour une faute de placement (`WindowSupplies.java:191`),
//! c'est-à-dire un rouge à moitié transparent — la boîte se voit *à travers*.
//!
//! **Une durée de zéro n'est pas « pas de durée ».** `null` n'expire jamais
//! (`:111`), `Duration.ZERO` expire au tick suivant (`:113`, comparaison stricte).
//! Le port garde la distinction en [`Option`].
//!
//! # L'ordre de retrait, en une phrase
//!
//! À chaque image, pour chaque boîte : `attemptStart` (qui pose le départ et appelle
//! `startRender`) **puis** le test d'expiration ; expirée, `stopRender` et retrait
//! de la carte **sans** `render` ; vivante, `render`. Le groupe dont plus rien ne
//! reste disparaît dans la même image (`HighlightManager.java:37-54`). C'est
//! [`crate::manager_01::highlight::Highlights::frame`] qui l'exécute ; ce fichier
//! ajoute les deux façons de vider avant de remplir, qui sont les seules du Java :
//! `clearHighlightsForKey` puis N `addHighlight` (`WindowSupplies.java:180-192`,
//! `WindowHutAllInventory.java:123-145`).
//!
//! # Ce que le port ne peut pas dessiner, et le dit
//!
//! Java dessine une boîte **épaisse** : `renderLineBox` épaissit l'AABB d'une
//! demi-largeur (`0.025f`, `:52`) et émet des **triangles** entre deux boîtes
//! imbriquées (`ColonyWorldRenderMacros.java:24-57` →
//! `WorldRenderMacros.populateRenderLineBox`, `VertexFormat.Mode.TRIANGLES`), en
//! **deux passes** : une passe `LINES_INSIDE_BLOCKS` dont le test de profondeur est
//! `GREATER` (elle ne se voit que *derrière* un bloc, et sa couleur est divisée par
//! deux, `:47-52`), puis une passe `LINES_OUTSIDE_BLOCKS` en `LEQUAL`, couleur
//! pleine (`:54-56`). Le SDK des mods n'a que deux profondeurs —
//! `WorldDepth::Tested` et `WorldDepth::ThroughWalls`
//! (`crates/horizon-mod-vocab/src/client/world_draw.rs:3-12`) — et sa largeur de
//! ligne est en **pixels**, pas en blocs. Le port rend donc le **squelette exact**
//! ([`Segment`] : les 12 arêtes de chaque boîte, deux passes, la couleur divisée par
//! deux) et `MANQUANT.md` §1 nomme les trois écarts : pas de `GREATER`, pas de
//! largeur en blocs, et aucun texte dans le monde.
//!
//! **Le texte est lui aussi une règle, et elle étonne.** `renderDebugText` fusionne
//! le texte **trois chaînes par ligne** (`:55`, l'argument `3`), en appelant
//! `List.toString()` sur chaque tranche (`WorldRenderMacros.java:983-984`) : quatre
//! textes font donc une ligne de trois et une ligne d'un, entre crochets et séparés
//! par des virgules. Et rien ne s'affiche au-delà de `8 * 8 * 16` blocs carrés
//! (`WorldRenderMacros.java:28`, `:967`), mesurés depuis le **coin** du bloc, pas
//! son centre.

use std::time::Duration;

use crate::manager_01::highlight::Highlights;
use crate::ui_window_03::inventory::{HIGHLIGHT_SECONDS, highlight as count_colour};
use crate::ui_window_07::supplies::Fault;

/// La couleur par défaut : blanc opaque (`TimedBoxRenderData.java:38`).
pub const DEFAULT_COLOUR: u32 = 0xFFFF_FFFF;

/// La largeur du trait, **en blocs** (`:52`, `0.025f`) : la moitié épaissit la
/// boîte de chaque côté.
pub const LINE_WIDTH: f32 = 0.025;

/// Le nombre de textes fusionnés par ligne affichée (`:55`, l'argument `3` de
/// `renderDebugText`).
pub const TEXT_PER_ROW: usize = 3;

/// La distance au-delà de laquelle le texte ne s'affiche plus, **au carré** et en
/// blocs : `MAX_DEBUG_TEXT_RENDER_DIST_SQUARED = 8 * 8 * 16`
/// (`WorldRenderMacros.java:28`, testé `:967`).
pub const TEXT_MAX_DIST_SQ: f64 = 8.0 * 8.0 * 16.0;

/// La couleur d'une boîte de faute de placement : `0x80FF0000`
/// (`WindowSupplies.java:191`).
pub const FAULT_COLOUR: u32 = 0x80FF_0000;

/// La durée d'une boîte de faute de placement (`WindowSupplies.java:192`) — la même
/// que celle de la loupe d'inventaire, [`HIGHLIGHT_SECONDS`].
pub const FAULT_SECONDS: u64 = 60;

/// La seconde passe de Java est toujours dessinée
/// (`ColonyWorldRenderMacros.java:47`, `showThroughBlocks = true` à l'appel de
/// `TimedBoxRenderData.java:52`).
pub const SHOW_THROUGH_BLOCKS: bool = true;

/// Le groupe des boîtes de placement (`WindowSupplies.java:45`).
pub const PLACEMENT_GROUP: &str = "placement";

/// Le groupe des boîtes de la loupe d'inventaire
/// (`WindowHutAllInventory.java:140`).
pub const LOCATE_GROUP: &str = "inventoryHighlight";

/// Laquelle des deux passes de Java une arête appartient
/// (`ColonyWorldRenderMacros.java:47-56`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java draws exactly two passes, and neither is optional
pub enum Pass {
    /// `LINES_INSIDE_BLOCKS` : test de profondeur `GREATER`, couleur divisée par
    /// deux — la boîte ne se voit que là où un bloc la recouvre.
    Ghost,
    /// `LINES_OUTSIDE_BLOCKS` : `LEQUAL`, couleur pleine — la boîte visible.
    Visible,
}

/// Une arête de la boîte, dans l'espace du monde et dans les unités de Java.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: a segment is its two ends, its colour, its thickness and its pass
pub struct Segment {
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub colour: u32,
    /// En blocs, comme Java (`:52`) : voir la note du module sur l'écart avec le SDK.
    pub width: f32,
    pub pass: Pass,
}

/// `TimedBoxRenderData` (`:18-93`) sans son appel de rendu.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the four fields Java's box carries
pub struct TimedBox {
    pos: [i32; 3],
    text: Vec<String>,
    duration: Option<Duration>,
    colour: u32,
}

impl TimedBox {
    /// `new TimedBoxRenderData(pos)` (`:43-46`) : la position seule, le texte vide,
    /// la durée `null` et la couleur blanche.
    pub fn new(pos: [i32; 3]) -> TimedBox {
        TimedBox {
            pos,
            text: Vec::new(),
            duration: None,
            colour: DEFAULT_COLOUR,
        }
    }

    /// `setDuration` (`:70-74`). `None` est le `null` de Java : la boîte vit jusqu'à
    /// ce que quelqu'un vide son groupe.
    pub fn with_duration(mut self, duration: Option<Duration>) -> TimedBox {
        self.duration = duration;
        self
    }

    /// `addText` (`:79-83`) : les textes s'**ajoutent**, dans cet ordre.
    pub fn with_text(mut self, text: impl Into<String>) -> TimedBox {
        self.text.push(text.into());
        self
    }

    /// `setColor` (`:88-92`), ARGB compris.
    pub fn with_colour(mut self, argb: u32) -> TimedBox {
        self.colour = argb;
        self
    }

    pub fn pos(&self) -> [i32; 3] {
        self.pos
    }

    pub fn text(&self) -> &[String] {
        &self.text
    }

    pub fn duration(&self) -> Option<Duration> {
        self.duration
    }

    pub fn colour(&self) -> u32 {
        self.colour
    }

    /// La durée en **secondes entières**, la seule que le gestionnaire connaisse :
    /// Java passe par `Duration.getSeconds()` (`HighlightManager.java:113`), qui
    /// tronque — 1 500 ms valent une seconde, pas deux.
    pub fn seconds(&self) -> Option<u64> {
        self.duration.map(|duration| duration.as_secs())
    }

    /// Les textes groupés par ligne affichée, trois par ligne et la dernière
    /// incomplète (`:55`, `WorldRenderMacros.java:983-984`).
    pub fn rows(&self) -> Vec<&[String]> {
        self.text.chunks(TEXT_PER_ROW).collect()
    }

    /// Le texte s'affiche-t-il depuis cette caméra ? Deux conditions :
    /// il y a du texte, et la distance au carré au **coin** du bloc est au plus
    /// `8 * 8 * 16` (`WorldRenderMacros.java:967`).
    pub fn shows_text(&self, camera: [f64; 3]) -> bool {
        if self.text.is_empty() {
            return false;
        }
        let dx = f64::from(self.pos[0]) - camera[0];
        let dy = f64::from(self.pos[1]) - camera[1];
        let dz = f64::from(self.pos[2]) - camera[2];
        dx * dx + dy * dy + dz * dz <= TEXT_MAX_DIST_SQ
    }

    /// `addHighlight(group, sub, this)` (`:77`) avec la durée de la boîte.
    ///
    /// **Le remplacement d'une sous-clé est celui du gestionnaire** : une boîte
    /// ré-ajoutée au même endroit repart de zéro avec son nouveau contenu — c'est ce
    /// qui fait qu'une boîte qui suit un bloc ne s'empile pas. Rien n'est recopié
    /// ici, [`Highlights::add`] le fait déjà.
    pub fn add_to(&self, highlights: &mut Highlights, group: &str, sub: &str) {
        highlights.add(group, sub, self.seconds());
    }

    /// Les arêtes à dessiner : `0.025` de large, l'AABB du bloc épaissi d'une
    /// demi-largeur, en deux passes et dans l'ordre de Java.
    ///
    /// `showThroughBlocks = true` (`:52`) fait dessiner la passe fantôme **en
    /// premier** (`ColonyWorldRenderMacros.java:47-52`), puis la visible (`:54-56`).
    /// La fantôme a chaque canal divisé par deux, alpha compris (`:51`).
    pub fn segments(&self) -> Vec<Segment> {
        let half = f64::from(LINE_WIDTH) / 2.0;
        let min = [
            f64::from(self.pos[0]) - half,
            f64::from(self.pos[1]) - half,
            f64::from(self.pos[2]) - half,
        ];
        let max = [
            f64::from(self.pos[0]) + 1.0 + half,
            f64::from(self.pos[1]) + 1.0 + half,
            f64::from(self.pos[2]) + 1.0 + half,
        ];
        // `minX2 = minX + width` (`:31`) et `maxX2 = maxX - width` (`:38`) : les deux
        // faces intérieures, qui donnent l'épaisseur du trait.
        let inner_min = [min[0] + f64::from(LINE_WIDTH), min[1] + f64::from(LINE_WIDTH), min[2] + f64::from(LINE_WIDTH)];
        let inner_max = [max[0] - f64::from(LINE_WIDTH), max[1] - f64::from(LINE_WIDTH), max[2] - f64::from(LINE_WIDTH)];

        let mut skeleton = box_edges(min, max);
        skeleton.extend(box_edges(inner_min, inner_max));

        let mut segments = Vec::with_capacity(skeleton.len() * 2);
        if SHOW_THROUGH_BLOCKS {
            for (from, to) in &skeleton {
                segments.push(Segment {
                    from: *from,
                    to: *to,
                    colour: halve(self.colour),
                    width: LINE_WIDTH,
                    pass: Pass::Ghost,
                });
            }
        }
        for (from, to) in &skeleton {
            segments.push(Segment {
                from: *from,
                to: *to,
                colour: self.colour,
                width: LINE_WIDTH,
                pass: Pass::Visible,
            });
        }
        segments
    }
}

/// Les 12 arêtes d'un pavé : quatre en bas, quatre en haut, quatre debout.
fn box_edges(min: [f64; 3], max: [f64; 3]) -> Vec<([f64; 3], [f64; 3])> {
    let corner = |x: bool, y: bool, z: bool| {
        [
            if x { max[0] } else { min[0] },
            if y { max[1] } else { min[1] },
            if z { max[2] } else { min[2] },
        ]
    };
    let mut out = Vec::with_capacity(12);
    for y in [false, true] {
        out.push((corner(false, y, false), corner(true, y, false)));
        out.push((corner(true, y, false), corner(true, y, true)));
        out.push((corner(true, y, true), corner(false, y, true)));
        out.push((corner(false, y, true), corner(false, y, false)));
    }
    for (x, z) in [(false, false), (true, false), (true, true), (false, true)] {
        out.push((corner(x, false, z), corner(x, true, z)));
    }
    out
}

/// `red / 2, green / 2, blue / 2, alpha / 2` (`ColonyWorldRenderMacros.java:51`) :
/// chaque canal divisé **indépendamment**, division entière.
fn halve(argb: u32) -> u32 {
    let a = (argb >> 24) & 0xFF;
    let r = (argb >> 16) & 0xFF;
    let g = (argb >> 8) & 0xFF;
    let b = argb & 0xFF;
    ((a / 2) << 24) | ((r / 2) << 16) | ((g / 2) << 8) | (b / 2)
}

// ---------------------------------------------------------------------------
// Les deux fabricants du Java
// ---------------------------------------------------------------------------

/// La boîte d'une faute de placement (`WindowSupplies.java:186-192`) : le texte de
/// la faute, `0x80FF0000`, soixante secondes.
///
/// Le texte est la **clé** de la faute ([`Fault::key`]) : Java appelle
/// `Component.translatable(...).getString()` (`:189`), donc il range la phrase
/// résolue ; le port n'a pas de table de langue et range la clé, que l'appelant
/// résout avant de dessiner.
pub fn fault_box(pos: [i32; 3], fault: Fault) -> TimedBox {
    TimedBox::new(pos)
        .with_text(fault.key())
        .with_colour(FAULT_COLOUR)
        .with_duration(Some(Duration::from_secs(FAULT_SECONDS)))
}

/// Le `confirm` de `WindowSupplies` : vider le groupe puis poser une boîte par
/// faute, sous-cles `"0"`, `"1"`, … (`:180-192`, `String.valueOf(i++)`).
///
/// **L'ordre compte** : `clearHighlightsForKey` d'abord (`:180`), les `addHighlight`
/// ensuite. Un appel qui placerait puis viderait ne laisserait rien. Rend le nombre
/// de boîtes posées.
pub fn place_faults(highlights: &mut Highlights, faults: &[([i32; 3], Fault)]) -> usize {
    highlights.clear(PLACEMENT_GROUP);
    for (index, (pos, fault)) in faults.iter().enumerate() {
        fault_box(*pos, *fault).add_to(highlights, PLACEMENT_GROUP, &index.to_string());
    }
    faults.len()
}

/// La boîte d'un rack qui contient l'item cherché
/// (`WindowHutAllInventory.java:134-145`) : le compte écrit dessus, la couleur de
/// [`crate::ui_window_03::inventory::highlight`] et soixante secondes.
///
/// `None` quand il n'y a rien à montrer : Java n'ajoute la boîte que sous
/// `count > 0` (`:137`), et [`crate::ui_window_03::inventory::highlight`] rend déjà
/// `None` pour un compte nul ou négatif — la règle n'est pas recopiée ici.
pub fn locate_box(pos: [i32; 3], count: i32) -> Option<TimedBox> {
    let colour = count_colour(count)?;
    Some(
        TimedBox::new(pos)
            .with_text(count.to_string())
            .with_colour(colour)
            .with_duration(Some(Duration::from_secs(HIGHLIGHT_SECONDS))),
    )
}

/// La sous-clé d'une boîte par position.
///
/// Java écrit `String.valueOf(blockPos)` (`WindowHutAllInventory.java:140`), donc
/// `BlockPos{x=…, y=…, z=…}` ; seule son **unicité** est une règle (deux boîtes au
/// même bloc se remplacent, deux boîtes à des blocs différents coexistent), et le
/// port garde l'unicité sans prétendre au texte de Java.
pub fn pos_key(pos: [i32; 3]) -> String {
    format!("[{}, {}, {}]", pos[0], pos[1], pos[2])
}

/// La loupe d'inventaire : vider le groupe puis poser une boîte par rack qui
/// contient quelque chose (`WindowHutAllInventory.java:123-145`).
///
/// Le vidage vient avant (`:123`), et c'est la sous-clé de position qui remplace une
/// boîte déjà posée au même bloc. Rend le nombre de boîtes posées.
pub fn locate_inventory(highlights: &mut Highlights, racks: &[([i32; 3], i32)]) -> usize {
    highlights.clear(LOCATE_GROUP);
    let mut placed = 0;
    for (pos, count) in racks {
        if let Some(boxed) = locate_box(*pos, *count) {
            boxed.add_to(highlights, LOCATE_GROUP, &pos_key(*pos));
            placed += 1;
        }
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager_01::highlight::Step;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    fn kinds(steps: &[Step]) -> Vec<(&'static str, &str, &str)> {
        steps
            .iter()
            .map(|step| {
                let (group, sub) = step.key();
                (step.kind(), group, sub)
            })
            .collect()
    }

    #[test]
    fn a_fresh_box_carries_its_position_only() {
        let boxed = TimedBox::new([3, 64, -7]);
        assert_eq!(boxed.pos(), [3, 64, -7]);
        assert!(boxed.text().is_empty(), "`:23` : la liste part vide");
        assert_eq!(boxed.duration(), None, "`:33` : le champ part à `null`");
        assert_eq!(boxed.colour(), 0xFFFF_FFFF, "`:38` : blanc opaque");
        assert_eq!(boxed.seconds(), None, "`null` n'a pas de secondes");
    }

    #[test]
    fn the_builders_append_text_and_keep_the_order() {
        let boxed = TimedBox::new([0, 0, 0])
            .with_text("first")
            .with_text("second")
            .with_text("third")
            .with_text("fourth")
            .with_colour(0x8012_3456)
            .with_duration(Some(Duration::from_secs(60)));
        assert_eq!(
            boxed.text(),
            ["first", "second", "third", "fourth"].as_slice(),
            "`:79-83` : `addText` ajoute, il ne remplace pas"
        );
        assert_eq!(boxed.colour(), 0x8012_3456);
        assert_eq!(boxed.seconds(), Some(60));
        let rows = boxed.rows();
        assert_eq!(rows.len(), 2, "quatre textes, trois par ligne (`:55`)");
        assert_eq!(rows[0], ["first", "second", "third"].as_slice());
        assert_eq!(rows[1], ["fourth"].as_slice(), "la dernière ligne est incomplète");
    }

    #[test]
    fn a_box_without_duration_never_expires() {
        let mut highlights = Highlights::new();
        TimedBox::new([0, 0, 0]).add_to(&mut highlights, "window", "box");
        assert_eq!(
            kinds(&highlights.frame(10)),
            vec![("start", "window", "box"), ("draw", "window", "box")]
        );
        for time in [11, 100_000, 40_000_000] {
            assert_eq!(
                kinds(&highlights.frame(time)),
                vec![("draw", "window", "box")],
                "`HighlightManager.java:111-115` : `null` ne teste rien"
            );
        }
    }

    #[test]
    fn a_sixty_second_box_lives_exactly_twelve_hundred_ticks_and_is_stopped_after() {
        let mut highlights = Highlights::new();
        let boxed = fault_box([1, 2, 3], Fault::NotWater);
        boxed.add_to(&mut highlights, PLACEMENT_GROUP, "0");
        assert_eq!(boxed.seconds(), Some(60));
        highlights.frame(1_000);
        assert_eq!(
            kinds(&highlights.frame(1_000 + 60 * 20)),
            vec![("draw", "placement", "0")],
            "`:113` : `start + 1200 < gameTime` est faux à 1200 pile"
        );
        assert_eq!(
            kinds(&highlights.frame(1_000 + 60 * 20 + 1)),
            vec![("stop", "placement", "0")],
            "un tick plus tard : `stopRender` et retrait, jamais un `render`"
        );
        assert_eq!(highlights.len(), 0);
        assert_eq!(highlights.groups(), 0, "`:51-54` : le groupe vide disparaît");
    }

    #[test]
    fn a_duration_with_milliseconds_is_truncated_to_whole_seconds() {
        // `getSeconds()` (`HighlightManager.java:113`) tronque : 1 500 ms = 1 s,
        // soit vingt ticks et non trente.
        let boxed = TimedBox::new([0, 0, 0])
            .with_duration(Some(Duration::from_millis(1_500)));
        assert_eq!(boxed.seconds(), Some(1));
        let mut highlights = Highlights::new();
        boxed.add_to(&mut highlights, "window", "box");
        highlights.frame(100);
        assert_eq!(
            kinds(&highlights.frame(120)),
            vec![("draw", "window", "box")],
            "vingt ticks après le départ, encore vivante"
        );
        assert_eq!(kinds(&highlights.frame(121)), vec![("stop", "window", "box")]);
    }

    #[test]
    fn re_adding_the_same_subkey_replaces_the_box_and_restarts_its_timer() {
        let mut highlights = Highlights::new();
        TimedBox::new([0, 0, 0])
            .with_text("1")
            .with_duration(Some(Duration::from_secs(1)))
            .add_to(&mut highlights, "window", "box");
        highlights.frame(10);
        TimedBox::new([0, 0, 0])
            .with_text("64")
            .with_duration(Some(Duration::from_secs(1)))
            .add_to(&mut highlights, "window", "box");
        assert_eq!(highlights.len(), 1, "`HighlightManager.java:77` : remplacée");
        assert_eq!(
            kinds(&highlights.frame(500)).first().map(|step| step.0),
            Some("start"),
            "un conteneur neuf, donc un départ neuf"
        );
    }

    #[test]
    fn a_fault_box_carries_the_fault_key_the_alert_colour_and_a_minute() {
        let boxed = fault_box([10, 70, -3], Fault::NotWater);
        assert_eq!(
            boxed.text(),
            ["item.supply.error.not_water"].as_slice(),
            "`WindowSupplies.java:189` : la clé du type en minuscules"
        );
        assert_eq!(boxed.colour(), 0x80FF_0000, "`:191`");
        assert_eq!(boxed.seconds(), Some(60), "`:192`");
        assert_eq!(boxed.pos(), [10, 70, -3], "`:188` : la position de la faute");
    }

    #[test]
    fn placing_faults_clears_the_group_first_and_the_second_pass_leaves_nothing_stale() {
        let mut highlights = Highlights::new();
        let faults = [
            ([0, 64, 0], Fault::NotSolid),
            ([1, 64, 0], Fault::NeedsAirAbove),
            ([2, 64, 0], Fault::InsideColony),
        ];
        assert_eq!(place_faults(&mut highlights, &faults), 3);
        assert_eq!(highlights.len(), 3);
        assert_eq!(highlights.groups(), 1);

        // Le joueur corrige deux blocs : une seule faute reste, et les deux autres
        // boîtes doivent avoir disparu — c'est `:180` avant `:186-192`.
        assert_eq!(place_faults(&mut highlights, &faults[..1]), 1);
        assert_eq!(highlights.len(), 1, "les trois anciennes sont parties");
        assert_eq!(
            kinds(&highlights.frame(50)),
            vec![("start", "placement", "0"), ("draw", "placement", "0")],
            "les sous-clés repartent de zéro (`String.valueOf(i++)`)"
        );
    }

    #[test]
    fn the_locate_boxes_skip_empty_racks_and_take_the_colour_of_the_inventory_window() {
        let mut highlights = Highlights::new();
        let racks = [
            ([0, 64, 0], 1),
            ([1, 64, 0], 0),
            ([2, 64, 0], 64),
            ([3, 64, 0], -2),
        ];
        assert_eq!(
            locate_inventory(&mut highlights, &racks),
            2,
            "`:137` : `count > 0` seulement, et `highlight()` rend déjà `None`"
        );
        assert_eq!(
            highlights
                .get(LOCATE_GROUP, "[0, 64, 0]")
                .and_then(|highlight| highlight.duration_seconds()),
            Some(60)
        );

        let one = locate_box([0, 64, 0], 1).expect("un exemplaire fait une boîte");
        assert_eq!(
            one.colour(),
            0x80FF_0700,
            "la couleur vient de `ui_window_03::inventory::highlight`, elle n'est pas recopiée"
        );
        assert_eq!(one.text(), ["1"].as_slice(), "`:143` : `addText(\"\" + count)`");
        assert_eq!(locate_box([0, 64, 0], 0), None);
    }

    #[test]
    fn two_racks_on_the_same_block_share_one_box_because_the_subkey_is_the_position() {
        let mut highlights = Highlights::new();
        let racks = [([4, 64, 4], 8), ([4, 64, 4], 32)];
        assert_eq!(locate_inventory(&mut highlights, &racks), 2);
        assert_eq!(highlights.len(), 1, "même sous-clé, donc remplacement");
        assert_eq!(pos_key([4, 64, 4]), "[4, 64, 4]");
        assert_ne!(pos_key([4, 64, 4]), pos_key([4, 64, 5]));
    }

    #[test]
    fn the_colour_survives_both_passes_and_the_ghost_one_is_halved_per_channel() {
        let boxed = TimedBox::new([0, 0, 0]).with_colour(0x80FF_0000);
        let segments = boxed.segments();
        assert_eq!(segments.len(), 48, "24 arêtes (deux boîtes), deux passes");
        assert!(
            segments[..24].iter().all(|segment| segment.pass == Pass::Ghost),
            "`:47-52` : la passe fantôme passe en premier"
        );
        assert!(segments[24..].iter().all(|segment| segment.pass == Pass::Visible));
        assert!(segments[..24].iter().all(|segment| segment.colour == 0x407F_0000));
        assert!(segments[24..].iter().all(|segment| segment.colour == 0x80FF_0000));
        assert!(
            segments.iter().all(|segment| (segment.width - LINE_WIDTH).abs() < f32::EPSILON),
            "`:52` : `0.025f` sur les deux passes"
        );
    }

    #[test]
    fn the_two_boxes_are_the_block_expanded_and_contracted_by_half_the_line() {
        let boxed = TimedBox::new([5, 10, 15]);
        let segments = boxed.segments();
        // La première arête de la boîte extérieure : le bas du côté nord.
        let first = segments[0];
        assert!(close(first.from[0], 5.0 - 0.0125), "`minX = minX - halfLine`");
        assert!(close(first.from[1], 10.0 - 0.0125));
        assert!(close(first.from[2], 15.0 - 0.0125));
        assert!(close(first.to[0], 6.0 + 0.0125), "`maxX = maxX + halfLine`");
        assert!(close(first.to[1], 10.0 - 0.0125));

        // La treizième arête est le même côté de la boîte intérieure.
        let inner = segments[12];
        assert!(close(inner.from[0], 5.0 + 0.0125), "`minX2 = minX + width`");
        assert!(close(inner.from[1], 10.0 + 0.0125));
        assert!(close(inner.to[0], 6.0 - 0.0125), "`maxX2 = maxX - width`");
    }

    #[test]
    fn the_text_shows_up_to_thirty_two_blocks_away_and_no_further() {
        let boxed = TimedBox::new([0, 0, 0]).with_text("64");
        assert!(boxed.shows_text([0.0, 0.0, 0.0]), "sur place");
        assert!(
            boxed.shows_text([32.0, 0.0, 0.0]),
            "`distanceToSqr <= 8*8*16` : 32 blocs pile passent (`:967`)"
        );
        assert!(!boxed.shows_text([32.0, 0.1, 0.0]), "un dixième de plus, non");
        assert!(
            !TimedBox::new([0, 0, 0]).shows_text([0.0, 0.0, 0.0]),
            "sans texte, rien à montrer"
        );
    }

    #[test]
    fn the_distance_is_measured_from_the_corner_of_the_block_and_not_its_centre() {
        // Une boîte au bloc (10, 64, 0) : son centre est à 10.5, son coin à 10.
        // Une caméra à 42.4 est à 31.9 du coin (affiché) et à 31.4 du centre — les
        // deux passent ; à 42.6 elle est à 32.1 du coin et à 32.1 du centre, et les
        // deux échouent. Le cas qui tranche est celui où seul le coin est à 32 pile.
        let boxed = TimedBox::new([10, 64, 0]).with_text("1");
        assert!(boxed.shows_text([42.0, 64.0, 0.0]), "32 blocs du coin (10)");
        assert!(
            !boxed.shows_text([42.01, 64.0, 0.0]),
            "un centième au-delà : Java mesure depuis `worldPos.getX()`, le coin"
        );
    }
}
