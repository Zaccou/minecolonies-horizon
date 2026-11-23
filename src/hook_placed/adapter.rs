//! Le pont depuis le hook **libre** du SDK : six arguments plats, un [`Outcome`].
//!
//! `Hooks::on_block_placed_by` (`crates/horizon-mod-vocab/src/hooks/on_block_placed_by.rs:25-42`)
//! est une seconde porte d'abonnement, à côté de l'`ItemPart` que
//! `wire_founding::hook::Placed` implémente déjà : le hook libre est déclaré sur
//! `impl Hooks for Mod` et reçoit ses six arguments un par un, sans
//! `OnBlockPlacedByEvent`. C'est cette porte-là qui n'avait pas de pont, et c'est
//! elle que ce fichier adapte.
//!
//! ```ignore
//! // dans `impl Hooks for Mod`, `src/lib.rs` — hors de ce dossier :
//! fn on_block_placed_by(
//!     &self,
//!     host: &mut dyn ServerHost,
//!     stack: &ItemStack,
//!     placer: Option<PlayerRef>,
//!     pos: [i32; 3],
//!     state: BlockState,
//!     _face: BlockFace,
//!     _click: [f64; 3],
//! ) {
//!     let outcome = hook_placed::on_block_placed_by(host, store, stack, placer, pos, state);
//!     // les écritures, par le `Writes` que `wire_founding` possède déjà.
//!     let _ = hook_placed::commit(&outcome, &mut manager, &mut writes);
//! }
//! ```
//!
//! **`face` et `click` ne traversent pas**, et c'est une mesure : la note du hook
//! les décrit comme le contexte de la pose (`hooks/on_block_placed_by.rs:38-41`),
//! et aucune règle de fondation ne les lit — `CreateColonyMessage` ne les reçoit
//! même pas. Les faire entrer dans [`PlacedFacts`] aurait ajouté deux champs qu'aucun
//! test ne peut faire échouer.
//!
//! **`store` est un paramètre, pas une lecture.** Le compound de manager se lit dans
//! `wire_founding::hook::store_at`, privé (`wire_founding/hook.rs:191-213`) :
//! `MANQUANT.md` §1. En attendant, l'appelant le passe — lu, ou refusé
//! ([`StoreFacts::Unreadable`]).
//!
//! **L'ordre des lectures est celui de `wire_founding::hook::heard`**
//! (`wire_founding/hook.rs:113-128`), et il compte : une pose qui n'est pas la
//! mairie coûte **un** `block_key` et rien d'autre, et une pose sans joueur ne coûte
//! **aucun** appel d'hôte (le test
//! `a_dispenser_is_answered_with_no_host_call_at_all` le tient).

use mod_api::{BlockState, Host, ItemStack, PlayerRef, ServerHost};

use crate::founding::Rules;
use crate::wire_founding::TOWN_HALL_BLOCK;

use super::{Ignore, LevelGround, Outcome, PlacedFacts, StoreFacts, placed};

/// Le hook libre, adapté : lit ce que la décision exige, et décide.
///
/// Ne rend pas un `Flow` : le hook du SDK n'en prend pas
/// (`hooks/on_block_placed_by.rs:25-42`), et il ne peut pas annuler la pose — le
/// bloc est déjà dans le monde quand il court (`:5-13`), ce qui est précisément
/// pourquoi un refus doit le retirer lui-même ([`Outcome::block`]).
#[allow(clippy::too_many_arguments)]
pub fn on_block_placed_by(
    host: &mut dyn ServerHost,
    store: StoreFacts<'_>,
    stack: &ItemStack,
    placer: Option<PlayerRef>,
    pos: [i32; 3],
    state: BlockState,
) -> Outcome {
    // 1. Un distributeur n'a pas de joueur (`on_block_placed_by.rs:10`) : rien à
    //    demander à l'hôte, pas même la clé du bloc.
    let Some(player) = placer else {
        return Outcome::Ignored(Ignore::NoPlacer);
    };

    // 2. La mairie, par son nom complet (`BlockHutTownHall.java:157-160`). Un
    //    `None` veut dire que le contenu n'est pas chargé : on ne reconnaît plus rien.
    let Some(town_hall) = host.block_key(TOWN_HALL_BLOCK) else {
        return Outcome::Ignored(Ignore::UnregisteredTownHall);
    };
    if state.block() != town_hall {
        return Outcome::Ignored(Ignore::OtherBlock);
    }

    // 3. Le niveau du joueur. Une poignée périmée n'en a plus, et une colonie sans
    //    niveau n'a pas de dimension à enregistrer (`Colony.java:917`).
    let Some(level) = player.level(&*host) else {
        return Outcome::Ignored(Ignore::NoLevel);
    };

    // 4. Les quatre faits que le bord du monde lit autour de la position. Aucun
    //    n'est inventé : `None` reste `None` et la décision en tire ce qu'elle en
    //    tire. Le nom de la dimension passe par la poignée, pas par le trait de
    //    niveaux : `level.dimension().id(host)` (`world/types.rs:334`,
    //    `mod_api_generated_host.rs:273-277`).
    let dimension = level.dimension().id(&*host);
    let name = player.name(&*host);
    let spawn = level.respawn_data(&*host).map(|data| data.pos);
    let ground = LevelGround {
        host: &*host,
        level,
        town_hall,
    };

    // 5. Les faits, groupés. Les champs sont publics pour ceci précisément : le bord
    //    du monde les remplit d'un coup, un test n'en remplit que ce qu'il exerce.
    let facts = PlacedFacts {
        pos,
        state,
        placer: Some(player),
        stack,
        town_hall: Some(town_hall),
        dimension: dimension.as_deref(),
        name: name.as_deref(),
        spawn,
        ground: &ground,
        store,
        rules: Rules::DEFAULT,
    };
    placed(&facts)
}
