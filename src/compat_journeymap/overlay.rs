//! What is drawn once the cells are known — the polygons, their two surfaces,
//! their two bands, their colours — and the five tests that decide when to throw
//! it all away and draw it again.
//!
//! Java reference: `ColonyBorderMapping.ColonyBorderOverlay` (`:200-474`),
//! `updatePending` in particular (`:370-463`).
//!
//! # Two bands, three surfaces, and the combination Java actually creates
//!
//! One colony's land is painted as **two independent sets**: the claimed chunks
//! (every chunk of the claim record) and the loaded chunks (the ones the colony
//! keeps ticking). Each set is turned into polygons, then each polygon becomes
//! up to two overlays:
//!
//! | band | fullscreen + webmap | minimap | the style that governs it |
//! | --- | --- | --- | --- |
//! | claimed | one overlay, labelled | one overlay, no text | `borderFullscreenStyle`, `borderMinimapStyle` |
//! | loaded | one overlay, labelled only if the claim outline is hidden | **none** | `borderLoadedStyle` |
//!
//! **The loaded band has no minimap overlay at all** (`:434-461` loops polygons
//! and creates only the fullscreen one). That is a deliberate asymmetry: the band
//! is a few chunks wide, and on the minimap it would cover the claim's own colour.
//!
//! # `FRAMED` and `FILLED` are the same call with a different shape
//!
//! `FILLED.equals(style) ? this.fill : this.stroke` (`:406-407`, `:421-422`,
//! `:446-447`): both draw a polygon, one with a translucent interior and one
//! without. `HIDDEN` is the only style that creates nothing. So the two styles
//! differ in one field — the fill opacity — and a test says so instead of
//! treating them as two code paths.
//!
//! # The colour is the team colour, and the loaded band is the same colour pushed
//!
//! `updateInfo` writes one colour into four shapes and the text
//! (`:335-341`) — the colony's team colour, which is
//! `colony.getTeamColonyColor().getColor()` (`:319`). The loaded band takes that
//! colour *intensified*: [`crate::compatibility::markers::intensify`] pushes each
//! channel that is the maximum to 255 and pulls the rest a quarter of the way to
//! 0, so a muted team colour still reads against the map — and so the band is
//! visibly the same hue as its colony, one step brighter.
//!
//! The label's background is the one colour *not* from the colony: a colony whose
//! team colour is black would draw black text on black, so Java flips the
//! background to light grey there (`:341`).

use crate::compatibility::markers::{BorderStyle, MarkerOptions};
use crate::compatibility::Documented;

/// `PolygonHelper.createChunksPolygon(this.chunks, 256)` (`:398`): the second
/// argument of the claim band's polygon grouping.
pub const CLAIM_GROUP: Documented<u16> = Documented::new(256, "ColonyBorderMapping.java:398");

/// `createChunksPolygon(this.loadedChunks, 258)` (`:438`): the loaded band's,
/// two more than the claim's. Nothing in the file says why they differ; the port
/// keeps both literals rather than picking one.
pub const LOADED_GROUP: Documented<u16> = Documented::new(258, "ColonyBorderMapping.java:438");

/// The claim shape's stroke width: `setStrokeWidth(4)` (`:263`, `:266`).
pub const CLAIM_STROKE_WIDTH: Documented<u8> = Documented::new(4, "ColonyBorderMapping.java:263");

/// The loaded shape's stroke width: `setStrokeWidth(2)` (`:269`, `:272`) — the
/// band is drawn thinner so it reads as inside the claim and not beside it.
pub const LOADED_STROKE_WIDTH: Documented<u8> = Documented::new(2, "ColonyBorderMapping.java:269");

/// The zoom at which the colony name stops being drawn: `setMaxZoom(2)` (`:281`).
/// With `setMinZoom(0)` (`:280`) the name shows on the two furthest zoom levels.
pub const TEXT_MAX_ZOOM: Documented<u8> = Documented::new(2, "ColonyBorderMapping.java:281");

/// The label's scale: `setScale(2f)` (`:282`).
pub const TEXT_SCALE: Documented<u8> = Documented::new(2, "ColonyBorderMapping.java:282");

/// The label background: `setBackgroundColor(0x000022)` (`:276`) — near-black
/// navy, with `setBackgroundOpacity(.5f)` (`:277`).
pub const TEXT_BACKGROUND: Documented<u32> =
    Documented::new(0x00_00_22, "ColonyBorderMapping.java:276");

/// The label background when the colony's colour is black:
/// `colour == ChatFormatting.BLACK.getColor() ? 0xDDDDDD : 0x000022` (`:341`).
pub const TEXT_BACKGROUND_ON_BLACK: Documented<u32> =
    Documented::new(0xDD_DD_DD, "ColonyBorderMapping.java:341");

/// `ChatFormatting.BLACK.getColor()`, the value `:341` compares against — `0`,
/// and the comparison is on the **whole** packed int, so only a real black hits
/// it.
pub const BLACK: Documented<i32> = Documented::new(0x00_00_00, "ColonyBorderMapping.java:341");

/// Which of the two sets a polygon belongs to. It is also the overlay's group
/// name stem in v5 (`"L_" + name + index`, `v5/ColonyBorderMapping.java:450`) and
/// nothing at all in v6, where the id is generated — see
/// [`crate::compat_journeymap::versions`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Band {
    /// The claim record: the chunks the colony owns.
    Claimed,
    /// The chunks the colony keeps ticking (`getTicketedChunks`, `:171`).
    Loaded,
}

impl Band {
    /// The polygon grouping argument, [`CLAIM_GROUP`] or [`LOADED_GROUP`].
    pub const fn group(self) -> u16 {
        match self {
            Band::Claimed => CLAIM_GROUP.value,
            Band::Loaded => LOADED_GROUP.value,
        }
    }

    /// The stroke width, 4 for a claim and 2 for the band inside it.
    pub const fn stroke_width(self) -> u8 {
        match self {
            Band::Claimed => CLAIM_STROKE_WIDTH.value,
            Band::Loaded => LOADED_STROKE_WIDTH.value,
        }
    }
}

/// A `Context.UI`: where an overlay is allowed to appear (`setActiveUIs`,
/// `:411`, `:426`, `:451`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Surface {
    /// The fullscreen map.
    Fullscreen,
    /// JourneyMap's webmap — the claim is the one thing it draws, so a claim
    /// gets a webmap overlay (`:411`, `:451`).
    Webmap,
    /// The minimap.
    Minimap,
}

impl Surface {
    /// The two surfaces a fullscreen polygon is put on:
    /// `setActiveUIs(Context.UI.Fullscreen, Context.UI.Webmap)` (`:411`, `:451`).
    pub const FULLSCREEN: [Surface; 2] = [Surface::Fullscreen, Surface::Webmap];

    /// Whether this surface is the minimap, which is the one that never gets a
    /// label on the claimed band and never gets the loaded band at all.
    pub const fn is_minimap(self) -> bool {
        matches!(self, Surface::Minimap)
    }
}

/// The two `ShapeProperties` Java keeps: fill on or off. `setFillOpacity(.2f)`
/// for the fill and `setFillOpacity(0)` for the stroke (`:264`, `:267`, `:270`,
/// `:273`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Shape {
    /// `BorderStyle.FILLED`: the interior is translucent.
    Fill,
    /// `BorderStyle.FRAMED`: the outline only.
    Stroke,
}

/// `FILLED.equals(style) ? this.fill : this.stroke` (`:406-407`), with `HIDDEN`
/// answering neither — the only style that draws nothing.
pub fn shape(style: BorderStyle) -> Option<Shape> {
    match style {
        BorderStyle::Hidden => None,
        BorderStyle::Framed => Some(Shape::Stroke),
        BorderStyle::Filled => Some(Shape::Fill),
    }
}

/// The label's background for a colony colour: light grey on black, the navy
/// otherwise (`:341`).
pub fn label_background(colour: i32) -> u32 {
    if colour == BLACK.value {
        TEXT_BACKGROUND_ON_BLACK.value
    } else {
        TEXT_BACKGROUND.value
    }
}

/// The three styles the options carry, copied out once per refresh so a change
/// is a comparison and not three field reads per polygon (`:372-374`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Styles {
    pub fullscreen: BorderStyle,
    pub minimap: BorderStyle,
    pub loaded: BorderStyle,
}

impl Styles {
    /// The three `getBorder…Style(options)` calls (`:372-374`), defaults
    /// included.
    pub fn of(options: &MarkerOptions) -> Styles {
        Styles {
            fullscreen: options.border_fullscreen,
            minimap: options.border_minimap,
            loaded: options.border_loaded,
        }
    }

    /// `enabled = permitted && !(HIDDEN && HIDDEN && HIDDEN)` (`:375-378`).
    pub fn any_drawn(self) -> bool {
        self.fullscreen.is_drawn() || self.minimap.is_drawn() || self.loaded.is_drawn()
    }
}

/// One overlay to hand to the map: everything `:401-431` and `:441-460` reads
/// before calling `jmap.show`.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Overlay {
    /// Which set the polygon came from.
    pub band: Band,
    /// Which UI it is active on.
    pub surface: Surface,
    /// Fill or stroke.
    pub shape: Shape,
    /// `setLabel(...)`: the colony name, or `None` for no label at all.
    pub label: Option<String>,
    /// `setTextProperties(this.text)` (true) or `this.noText` (false) —
    /// `:412`, `:427`, `:452`.
    pub text: bool,
}

impl Overlay {
    /// The 5 piled-up conditions of `:404-415`: a claimed chunk's fullscreen
    /// overlay is created only when the fullscreen style is drawn, and it is
    /// labelled only when `colonyname` is on (`:413`).
    fn claimed_fullscreen(style: BorderStyle, colony_name: &str, show_name: bool) -> Option<Overlay> {
        let shape = shape(style)?;
        Some(Overlay {
            band: Band::Claimed,
            surface: Surface::Fullscreen,
            shape,
            label: show_name.then(|| colony_name.to_owned()),
            text: true,
        })
    }

    /// The minimap overlay of a claim (`:419-430`): it carries `noText`
    /// (`:427`), so no label and no text properties — the name is on the
    /// fullscreen map and nowhere else on the minimap.
    fn claimed_minimap(style: BorderStyle) -> Option<Overlay> {
        let shape = shape(style)?;
        Some(Overlay {
            band: Band::Claimed,
            surface: Surface::Minimap,
            shape,
            label: None,
            text: false,
        })
    }

    /// The loaded band's one overlay (`:444-459`): fullscreen only, and
    /// labelled **only when the claim outline is hidden** (`:453-456`) — a band
    /// inside a labelled claim would print the name twice.
    fn loaded_fullscreen(
        style: BorderStyle,
        colony_name: &str,
        show_name: bool,
        claim_hidden: bool,
    ) -> Option<Overlay> {
        let shape = shape(style)?;
        let caption = show_name && claim_hidden;
        Some(Overlay {
            band: Band::Loaded,
            surface: Surface::Fullscreen,
            shape,
            label: caption.then(|| colony_name.to_owned()),
            text: true,
        })
    }
}

/// Everything one polygon of one band produces, in Java's order: claimed
/// fullscreen, claimed minimap, then the loaded fullscreen (`:401-431`, then
/// `:441-460`).
///
/// `polygons` is the number of polygons the grouping produced — a question this
/// module does not answer, because it is `PolygonHelper.createChunksPolygon`'s
/// and that class is JourneyMap's (`MANQUANT.md` §2). Java creates the same
/// overlay block once per polygon (`:401`, `:441`), so the count is the only
/// thing missing and it is a parameter.
pub fn plan(
    band: Band,
    styles: Styles,
    colony_name: &str,
    show_name: bool,
    polygons: usize,
) -> Vec<Overlay> {
    let claim_hidden = !styles.fullscreen.is_drawn();
    let mut overlays = Vec::new();
    for _ in 0..polygons {
        match band {
            Band::Claimed => {
                overlays.extend(Overlay::claimed_fullscreen(styles.fullscreen, colony_name, show_name));
                overlays.extend(Overlay::claimed_minimap(styles.minimap));
            }
            Band::Loaded => {
                overlays.extend(Overlay::loaded_fullscreen(
                    styles.loaded,
                    colony_name,
                    show_name,
                    claim_hidden,
                ));
            }
        }
    }
    overlays
}

/// The answer to "must this colony's overlays be thrown away and redrawn".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Decision {
    /// `enabled` (`:375`): permitted, and at least one style drawn.
    pub enabled: bool,
    /// `this.dirty` after the five `|=` of `:380-384`.
    pub rebuild: bool,
}

/// The `dirty` / `overlays` / three-style fields of one `ColonyBorderOverlay`,
/// with the rule that reads them (`:215-220`, `:370-392`).
///
/// Split from [`crate::compatibility::markers::BorderOverlay`] because the two
/// answer different questions: that one is the **record** — what `border.json`
/// stores — and this one is the **sticky flag** that makes the redraw happen
/// once. A record has no `dirty`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Tracker {
    dirty: bool,
    live: usize,
    styles: Styles,
}

impl Tracker {
    /// `dirty = false`, no overlays, three styles `HIDDEN` — Java's field
    /// initialisers (`:215-220`).
    pub const fn new() -> Tracker {
        Tracker {
            dirty: false,
            live: 0,
            styles: Styles {
                fullscreen: BorderStyle::Hidden,
                minimap: BorderStyle::Hidden,
                loaded: BorderStyle::Hidden,
            },
        }
    }

    /// `this.dirty |= changed` — what `updateChunks` (`:295`),
    /// `updateLoadedChunks` (`:306`) and `updateInfo`'s caller do when a set or a
    /// colony fact moved.
    pub fn note(&mut self) {
        self.dirty = true;
    }

    /// How many overlays are currently on the map, `overlays.size()`.
    pub fn live(&self) -> usize {
        self.live
    }

    /// Whether a redraw is still owed from a set change, even if nothing else
    /// differs.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// The five `dirty |=` of `:380-384`, plus the answer Java computes first.
    ///
    /// - a colony that just lost the permission, or whose last style was just
    ///   turned off, must **remove** what it drew (`:380`);
    /// - a colony that just gained the permission, with claimed chunks and
    ///   nothing on the map, must **build** it (`:381`) — note the condition is
    ///   `chunks`, the *claimed* set: a colony with loaded chunks and no claim
    ///   never reaches this branch;
    /// - any of the three styles moving repairs what is drawn (`:382-384`).
    ///
    /// Everything else — a chunk added while overlays are already live — goes
    /// through [`Tracker::note`] and not through here.
    pub fn refresh(&mut self, options: &MarkerOptions, permitted: bool, has_claimed: bool) -> Decision {
        let styles = Styles::of(options);
        let enabled = permitted && styles.any_drawn();

        let mut dirty = self.dirty;
        dirty |= !enabled && self.live > 0;
        dirty |= enabled && self.live == 0 && has_claimed;
        dirty |= styles != self.styles;

        self.styles = styles;
        Decision {
            enabled,
            rebuild: dirty,
        }
    }

    /// `this.dirty = false` — set **only** inside the two `playerAccepts`
    /// blocks (`:396`, `:436`), never on the empty path.
    ///
    /// That is why this is a separate call and not part of [`Tracker::refresh`]:
    /// Java leaves `dirty` set when the player has the polygon display off, and
    /// the next client tick asks again. A port that cleared it unconditionally
    /// would stop trying the moment the player toggles the display back on,
    /// which is the one moment it must try.
    pub fn built(&mut self, live: usize) {
        self.live = live;
        self.dirty = false;
    }
}

impl Default for Tracker {
    fn default() -> Self {
        Tracker::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(fullscreen: BorderStyle, minimap: BorderStyle, loaded: BorderStyle) -> MarkerOptions {
        MarkerOptions {
            border_fullscreen: fullscreen,
            border_minimap: minimap,
            border_loaded: loaded,
            ..MarkerOptions::default()
        }
    }

    #[test]
    fn framed_and_filled_are_the_same_overlay_with_a_different_shape() {
        // `FILLED ? this.fill : this.stroke` (`:406-407`).
        assert_eq!(shape(BorderStyle::Filled), Some(Shape::Fill));
        assert_eq!(shape(BorderStyle::Framed), Some(Shape::Stroke));
        assert_eq!(shape(BorderStyle::Hidden), None);
    }

    #[test]
    fn the_defaults_draw_a_filled_claim_on_the_fullscreen_map_and_a_framed_minimap() {
        // `FILLED` / `FRAMED` / `HIDDEN` (`JourneymapOptions.java:35-37`).
        let styles = Styles::of(&MarkerOptions::default());
        assert!(styles.any_drawn());
        let overlays = plan(Band::Claimed, styles, "Aurore", true, 1);
        assert_eq!(overlays.len(), 2, "one fullscreen, one minimap");
        assert_eq!(overlays[0].surface, Surface::Fullscreen);
        assert_eq!(overlays[0].shape, Shape::Fill);
        assert_eq!(overlays[1].surface, Surface::Minimap);
        assert_eq!(overlays[1].shape, Shape::Stroke, "FRAMED is the default minimap");
    }

    #[test]
    fn one_overlay_block_per_polygon_and_the_count_is_the_callers() {
        // `for (final MapPolygonWithHoles polygon : polygons)` (`:401`, `:441`).
        let styles = Styles::of(&MarkerOptions::default());
        assert_eq!(plan(Band::Claimed, styles, "A", true, 0).len(), 0);
        assert_eq!(plan(Band::Claimed, styles, "A", true, 3).len(), 6);
    }

    #[test]
    fn the_loaded_band_has_no_minimap_overlay() {
        // `:434-461` creates the fullscreen one and nothing else.
        let styles = Styles::of(&options(
            BorderStyle::Filled,
            BorderStyle::Filled,
            BorderStyle::Filled,
        ));
        let overlays = plan(Band::Loaded, styles, "Aurore", true, 1);
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].surface, Surface::Fullscreen);
        assert_eq!(overlays[0].band, Band::Loaded);
        assert!(!overlays[0].surface.is_minimap());
    }

    #[test]
    fn a_hidden_style_creates_nothing() {
        // `!HIDDEN.equals(style)` guards each block (`:404`, `:419`, `:444`).
        let styles = Styles::of(&options(BorderStyle::Hidden, BorderStyle::Hidden, BorderStyle::Hidden));
        assert_eq!(plan(Band::Claimed, styles, "A", true, 5), Vec::new());
        assert_eq!(plan(Band::Loaded, styles, "A", true, 5), Vec::new());
        assert!(!styles.any_drawn());
    }

    #[test]
    fn the_minimap_carries_no_text_at_all() {
        // `setTextProperties(this.noText)` (`:427`), `noText` built with no active
        // UI (`:285`).
        let styles = Styles::of(&MarkerOptions::default());
        let minimap = plan(Band::Claimed, styles, "Aurore", true, 1)
            .into_iter()
            .find(|overlay| overlay.surface.is_minimap())
            .expect("the default minimap style is FRAMED");
        assert!(!minimap.text);
        assert_eq!(minimap.label, None, "the colony name is on the fullscreen map");
    }

    #[test]
    fn the_colony_name_obeys_its_own_option() {
        // `setLabel(this.colonyName)` (`:413`) behind `colonyname` (`:179-180`).
        let styles = Styles::of(&MarkerOptions::default());
        let named = plan(Band::Claimed, styles, "Aurore", true, 1);
        assert_eq!(named[0].label.as_deref(), Some("Aurore"));
        let anonymous = plan(Band::Claimed, styles, "Aurore", false, 1);
        assert_eq!(anonymous[0].label, None);
        assert_eq!(anonymous[0].text, true, "the properties stay, only the label goes");
    }

    #[test]
    fn the_loaded_band_is_labelled_only_when_the_claim_outline_is_hidden() {
        // `if (HIDDEN.equals(fullscreenStyle)) { overlay.setLabel(...) }` (`:453-456`).
        let both = Styles::of(&options(BorderStyle::Filled, BorderStyle::Framed, BorderStyle::Filled));
        assert_eq!(plan(Band::Loaded, both, "Aurore", true, 1)[0].label, None);
        let claim_off = Styles::of(&options(BorderStyle::Hidden, BorderStyle::Framed, BorderStyle::Filled));
        assert_eq!(
            plan(Band::Loaded, claim_off, "Aurore", true, 1)[0].label.as_deref(),
            Some("Aurore")
        );
        let names_off = Styles::of(&options(BorderStyle::Hidden, BorderStyle::Framed, BorderStyle::Filled));
        assert_eq!(plan(Band::Loaded, names_off, "Aurore", false, 1)[0].label, None);
    }

    #[test]
    fn the_two_bands_keep_their_own_grouping_and_stroke_width() {
        // `createChunksPolygon(..., 256)` and `(..., 258)` (`:398`, `:438`);
        // `setStrokeWidth(4)` and `(2)` (`:263`, `:269`).
        assert_eq!(Band::Claimed.group(), 256);
        assert_eq!(Band::Loaded.group(), 258);
        assert_eq!(Band::Claimed.stroke_width(), 4);
        assert_eq!(Band::Loaded.stroke_width(), 2);
        assert_ne!(CLAIM_GROUP.value, LOADED_GROUP.value, "two literals, not one");
    }

    #[test]
    fn a_black_team_colour_moves_the_label_background_and_nothing_else() {
        // `colour == ChatFormatting.BLACK.getColor() ? 0xDDDDDD : 0x000022` (`:341`).
        assert_eq!(label_background(0x0000_0000), TEXT_BACKGROUND_ON_BLACK.value);
        assert_eq!(label_background(0x00_00_01), TEXT_BACKGROUND.value);
        assert_eq!(label_background(0x00FF_0000), TEXT_BACKGROUND.value);
        assert_eq!(TEXT_MAX_ZOOM.value, 2);
        assert_eq!(TEXT_SCALE.value, 2);
    }

    #[test]
    fn a_fresh_tracker_draws_nothing_and_owes_nothing() {
        let tracker = Tracker::new();
        assert_eq!(tracker.live(), 0);
        assert!(!tracker.is_dirty());
    }

    #[test]
    fn the_first_chunk_builds_the_outline() {
        // `enabled && overlays.isEmpty() && !chunks.isEmpty()` (`:381`).
        let mut tracker = Tracker::new();
        let decision = tracker.refresh(&MarkerOptions::default(), true, true);
        assert!(decision.enabled);
        assert!(decision.rebuild, "nothing live yet, so build");
        tracker.built(2);
        let again = tracker.refresh(&MarkerOptions::default(), true, true);
        assert!(!again.rebuild, "live overlays and the same styles: nothing to do");
    }

    #[test]
    fn loaded_chunks_alone_never_wake_the_outline() {
        // The third clause reads `chunks`, the claimed set (`:381`). The first
        // refresh is dirty for another reason: Java's three style fields start
        // `HIDDEN` (`:218-220`) and the options are not, so `:382-384` fires once.
        let mut tracker = Tracker::new();
        assert!(
            tracker.refresh(&MarkerOptions::default(), true, false).rebuild,
            "the styles move from HIDDEN to the defaults"
        );
        tracker.built(0);
        let decision = tracker.refresh(&MarkerOptions::default(), true, false);
        assert!(decision.enabled);
        assert!(!decision.rebuild, "a colony with no claim has nothing to outline");
    }

    #[test]
    fn losing_the_permission_tears_the_outline_down() {
        // `!enabled && !overlays.isEmpty()` (`:380`).
        let mut tracker = Tracker::new();
        tracker.built(3);
        let decision = tracker.refresh(&MarkerOptions::default(), false, true);
        assert!(!decision.enabled);
        assert!(decision.rebuild, "what is drawn must go");
    }

    #[test]
    fn turning_the_last_style_off_is_the_same_teardown_as_losing_the_permission() {
        // `:375-378` folds the three styles into `enabled`.
        let mut tracker = Tracker::new();
        tracker.built(2);
        let off = options(BorderStyle::Hidden, BorderStyle::Hidden, BorderStyle::Hidden);
        let decision = tracker.refresh(&off, true, true);
        assert!(!decision.enabled);
        assert!(decision.rebuild);
    }

    #[test]
    fn any_of_the_three_styles_moving_repairs_the_drawing() {
        // `:382-384`, one `|=` per style.
        for moved in [
            options(BorderStyle::Framed, BorderStyle::Framed, BorderStyle::Hidden),
            options(BorderStyle::Filled, BorderStyle::Hidden, BorderStyle::Hidden),
            options(BorderStyle::Filled, BorderStyle::Framed, BorderStyle::Filled),
        ] {
            let mut tracker = Tracker::new();
            tracker.refresh(&MarkerOptions::default(), true, true);
            tracker.built(2);
            assert!(
                tracker.refresh(&moved, true, true).rebuild,
                "a style changed and the map must follow"
            );
        }
    }

    #[test]
    fn a_set_change_keeps_asking_until_it_is_drawn() {
        // `dirty` is only cleared inside the `playerAccepts` block (`:396`).
        let mut tracker = Tracker::new();
        tracker.built(2);
        tracker.note();
        assert!(tracker.is_dirty());
        assert!(tracker.refresh(&MarkerOptions::default(), true, true).rebuild);
        assert!(tracker.is_dirty(), "the refresh did not draw, so it is still owed");
        tracker.built(2);
        assert!(!tracker.is_dirty());
        assert!(!tracker.refresh(&MarkerOptions::default(), true, true).rebuild);
    }

    #[test]
    fn a_permission_that_comes_back_rebuilds_even_though_the_styles_never_moved() {
        // `enabled` flips and `:381` sees live == 0 with claimed chunks.
        let mut tracker = Tracker::new();
        tracker.refresh(&MarkerOptions::default(), false, true);
        tracker.built(0);
        assert!(tracker.refresh(&MarkerOptions::default(), true, true).rebuild);
    }

    #[test]
    fn the_option_values_are_read_on_every_refresh_not_cached_at_birth() {
        // `:372-374` calls the three getters each time `updatePending` runs.
        let mut tracker = Tracker::new();
        tracker.refresh(&options(BorderStyle::Hidden, BorderStyle::Hidden, BorderStyle::Hidden), true, true);
        tracker.built(0);
        let now_on = tracker.refresh(&MarkerOptions::default(), true, true);
        assert!(now_on.enabled);
        assert!(now_on.rebuild);
    }
}
