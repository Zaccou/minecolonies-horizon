//! Les quatre drapeaux d'un but (`Goal.Flag`) et le masque qui en découle.
//!
//! Java référence : `api/entity/CustomGoalSelector.java`. Le fichier ne nomme
//! jamais les drapeaux : il ne lit que `Goal.Flag.values()` (`:62`, `:166`, `:186`)
//! et `Goal.Flag.values().length` (`:62`). Tout ce que le sélecteur sait d'un
//! drapeau, c'est **son ordinal**, et tout ce qu'il en fait, c'est un tableau de
//! taille quatre (`:42`, `:57`).
//!
//! Le port remplace ces deux `boolean[FLAG_COUNT]` par un unique [`Flags`], un
//! masque de bits : un but *est* l'ensemble des drapeaux qu'il réclame, et deux
//! buts sont incompatibles exactement quand leurs masques se croisent. C'est la
//! seule lecture possible de `:40` — « By vanilla design there is max 1 running
//! goal per flag » — et c'est ce qui donne un calcul à tester au lieu d'un
//! parcours de tableau.
//!
//! **L'ordre des ordinaux n'a aucune influence sur une décision.** `:166` et
//! `:186` parcourent les quatre drapeaux pour *savoir si l'un d'eux est pris*, pas
//! pour choisir entre eux ; `:222` parcourt les drapeaux du but qui démarre pour
//! poser un arrêt et une reprise, opération commutative. L'ordre retenu ici est
//! celui de l'enum vanilla, `MOVE, LOOK, JUMP, TARGET` (`net.minecraft.world.entity.ai.goal.Goal`),
//! pour que `bit()` et le tableau de `:42` se lisent dans le même sens.
//!
//! **Le SDK a déjà un masque de drapeaux.** `mod_api::GoalFlags`
//! (`horizon-mod-vocab/src/entity/goals.rs:70-98`) porte exactement les quatre
//! bits, en `MOVE=1`, `LOOK=2`, `JUMP=4`, `TARGET=8`. Ce module ne le remplace
//! pas : il garde [`Flags`] parce que le sélecteur a besoin d'**itérer** les
//! drapeaux dans l'ordre des ordinaux (`:166`, `:222`), de les **nommer**
//! (`Refusal::FlagDisabled(MOVE)`) et de les **croiser** (`:186`), trois choses
//! qu'un type de fil (`GoalFlags` : champ privé, « mods cannot build or
//! destructure it », `contains` en inclusion) ne donne pas. L'encodage commun est
//! vérifié, pas supposé : [`Flags::from_goal_flags`], [`Flags::to_goal_flags`], et
//! le test `the_mask_is_the_sdk_goal_flags_encoding`.

use core::fmt;
use mod_api::GoalFlags;

/// Le nombre de drapeaux : `Goal.Flag.values().length`
/// (`CustomGoalSelector.java:62`), qui vaut 4 depuis que `TARGET` a rejoint
/// `MOVE`, `LOOK` et `JUMP`.
pub const FLAG_COUNT: usize = 4;

/// Un `Goal.Flag` : ce qu'un but réclame pour tourner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the four constants of vanilla `Goal.Flag`, and no other exists
pub enum Flag {
    /// `MOVE` — le déplacement de l'entité.
    Move,
    /// `LOOK` — son regard.
    Look,
    /// `JUMP` — son saut (nager, monter).
    Jump,
    /// `TARGET` — la cible qu'il poursuit.
    Target,
}

impl Flag {
    /// Les quatre, dans l'ordre de l'enum vanilla — l'ordre du tableau de `:42`.
    pub const ALL: [Flag; FLAG_COUNT] = [Flag::Move, Flag::Look, Flag::Jump, Flag::Target];

    /// L'ordinal Java, c'est-à-dire l'indice du tableau `flagGoalsArray` (`:42`).
    pub const fn ordinal(self) -> usize {
        match self {
            Flag::Move => 0,
            Flag::Look => 1,
            Flag::Jump => 2,
            Flag::Target => 3,
        }
    }

    /// Le nom Java, pour un message de refus lisible.
    pub const fn java_name(self) -> &'static str {
        match self {
            Flag::Move => "Goal.Flag.MOVE",
            Flag::Look => "Goal.Flag.LOOK",
            Flag::Jump => "Goal.Flag.JUMP",
            Flag::Target => "Goal.Flag.TARGET",
        }
    }
}

/// Un ensemble de drapeaux, en masque de bits.
///
/// `Flags::NONE` est l'ensemble vide : c'est un but **sans drapeau**, celui que
/// `:209` appelle `!hasFlags` et que `:218` fait démarrer sans consulter le
/// tableau — donc que rien ne peut arrêter par préemption.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Flags(u8);

/// Un drapeau déclaré deux fois dans la même liste.
///
/// `setFlags` en Java reçoit un `EnumSet` (`LookAtEntityInteractGoal.java:17`) :
/// un doublon y est absorbé sans un mot. Un masque fait exactement pareil — c'est
/// pourquoi le port offre [`Flags::try_of`], qui le **nomme** au lieu de le taire,
/// pour tout appelant qui construit une liste de drapeaux à partir d'une donnée
/// (une déclaration de mod, un fichier de contenu).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RepeatedFlag(pub Flag);

impl fmt::Display for RepeatedFlag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "drapeau {} déclaré deux fois", self.0.java_name())
    }
}

impl Flags {
    /// Aucun drapeau. `new boolean[FLAG_COUNT]` tout à `false`.
    pub const NONE: Flags = Flags(0);

    /// Les quatre drapeaux.
    pub const ALL: Flags = Flags((1 << FLAG_COUNT) - 1);

    /// Le masque d'un seul drapeau, `1 << ordinal`.
    pub const fn bit(flag: Flag) -> Flags {
        Flags(1u8 << flag.ordinal())
    }

    /// Le masque d'une liste de drapeaux, en `const` — pour les tables de
    /// [`super::table`], où un doublon est une faute de frappe qu'on veut voir
    /// casser la compilation.
    ///
    /// # Panics
    ///
    /// Si un drapeau est répété. En `const`, la panique arrive à la compilation ;
    /// pour une liste venue d'ailleurs, utiliser [`Flags::try_of`].
    pub const fn of(flags: &[Flag]) -> Flags {
        let mut bits = 0u8;
        let mut i = 0;
        while i < flags.len() {
            let bit = 1u8 << flags[i].ordinal();
            if bits & bit != 0 {
                panic!("Flags::of: drapeau répété (utiliser Flags::try_of)");
            }
            bits |= bit;
            i += 1;
        }
        Flags(bits)
    }

    /// Le masque d'une liste de drapeaux, en refusant le doublon par son nom.
    pub fn try_of(flags: &[Flag]) -> Result<Flags, RepeatedFlag> {
        let mut bits = 0u8;
        for flag in flags {
            let bit = 1u8 << flag.ordinal();
            if bits & bit != 0 {
                return Err(RepeatedFlag(*flag));
            }
            bits |= bit;
        }
        Ok(Flags(bits))
    }

    /// Le masque brut, pour un rapport ou une comparaison.
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// Vrai si aucun drapeau n'est réclamé — le `!hasFlags` de `:209` et `:218`.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Vrai si `flag` est dans l'ensemble. C'est `goal.getFlags().contains(...)`
    /// de `:166` et `:186`.
    pub const fn contains(self, flag: Flag) -> bool {
        self.0 & (1u8 << flag.ordinal()) != 0
    }

    /// Vrai si les deux ensembles partagent au moins un drapeau : **c'est la
    /// définition de l'incompatibilité**, puisque `:40` impose un but par drapeau.
    pub const fn conflicts_with(self, other: Flags) -> bool {
        self.0 & other.0 != 0
    }

    /// Le masque des drapeaux que les deux réclament — l'incompatibilité
    /// elle-même, nommée, quand on veut dire *lesquels* plutôt que *si*.
    pub const fn intersection(self, other: Flags) -> Flags {
        Flags(self.0 & other.0)
    }

    /// L'union, pour composer une liste en plusieurs morceaux.
    pub const fn union(self, other: Flags) -> Flags {
        Flags(self.0 | other.0)
    }

    /// Sans `other`.
    pub const fn minus(self, other: Flags) -> Flags {
        Flags(self.0 & !other.0)
    }

    /// Le premier drapeau présent dans l'ordre des ordinaux, `None` si vide.
    ///
    /// `:166` et `:186` parcourent les quatre dans cet ordre ; c'est ce qui donne
    /// au refus de `isPreemptedByAll` un drapeau *nommable* plutôt qu'un booléen.
    pub const fn first(self) -> Option<Flag> {
        let mut i = 0;
        while i < FLAG_COUNT {
            if self.0 & (1u8 << i) != 0 {
                return Some(Flag::ALL[i]);
            }
            i += 1;
        }
        None
    }

    /// Les drapeaux présents, dans l'ordre des ordinaux. `:222` parcourt
    /// `currentGoal.getFlags()`, un `EnumSet`, donc exactement cet ordre.
    pub fn iter(self) -> impl Iterator<Item = Flag> {
        Flag::ALL.into_iter().filter(move |flag| self.contains(*flag))
    }

    /// Le nombre de drapeaux réclamés.
    pub const fn count(self) -> usize {
        (self.0 as u32).count_ones() as usize
    }

    /// Le masque du SDK, au même encodage : `GoalFlags` est ce qu'une
    /// déclaration de mod écrit (`EntityPart::register_goals`), `Flags` ce que le
    /// sélecteur calcule.
    pub const fn to_goal_flags(self) -> GoalFlags {
        let mut out = GoalFlags::NONE;
        if self.contains(Flag::Move) {
            out = out.union(GoalFlags::MOVE);
        }
        if self.contains(Flag::Look) {
            out = out.union(GoalFlags::LOOK);
        }
        if self.contains(Flag::Jump) {
            out = out.union(GoalFlags::JUMP);
        }
        if self.contains(Flag::Target) {
            out = out.union(GoalFlags::TARGET);
        }
        out
    }

    /// Le masque d'un `GoalFlags`, en ignorant les bits que le sélecteur ne
    /// connaît pas — il n'y en a pas aujourd'hui, et le test le vérifie.
    pub const fn from_goal_flags(flags: GoalFlags) -> Flags {
        Flags(flags.bits() & Flags::ALL.0)
    }
}

impl fmt::Display for Flags {
    /// `MOVE|LOOK`, ou `-` pour l'ensemble vide. Sert aux messages des tests et
    /// des refus.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return f.write_str("-");
        }
        let mut first = true;
        for flag in self.iter() {
            if !first {
                f.write_str("|")?;
            }
            let name = flag.java_name();
            // `Goal.Flag.MOVE` -> `MOVE`
            f.write_str(name.strip_prefix("Goal.Flag.").unwrap_or(name))?;
            first = false;
        }
        Ok(())
    }
}

impl fmt::Debug for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Flags({self})")
    }
}

impl From<Flag> for Flags {
    fn from(flag: Flag) -> Flags {
        Flags::bit(flag)
    }
}

impl FromIterator<Flag> for Flags {
    fn from_iter<I: IntoIterator<Item = Flag>>(iter: I) -> Flags {
        iter.into_iter()
            .fold(Flags::NONE, |acc, flag| acc.union(Flags::bit(flag)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // `Goal.Flag.values().length` (CustomGoalSelector.java:62) vaut 4 : le
    // tableau de `:42` a une entrée par constant de l'enum vanilla.
    #[test]
    fn there_are_four_flags_and_the_table_covers_them() {
        assert_eq!(FLAG_COUNT, 4);
        assert_eq!(Flag::ALL.len(), FLAG_COUNT);
        let mut seen = Flags::NONE;
        for flag in Flag::ALL {
            assert!(!seen.contains(flag));
            seen = seen.union(Flags::bit(flag));
        }
        assert_eq!(seen, Flags::ALL);
    }

    // L'ordinal est l'indice du tableau `flagGoalsArray` (`:42`, lu en `:166`).
    #[test]
    fn the_ordinals_are_contiguous_and_index_the_array() {
        for (index, flag) in Flag::ALL.into_iter().enumerate() {
            assert_eq!(flag.ordinal(), index);
            assert_eq!(Flags::bit(flag).bits(), 1u8 << index);
        }
    }

    // `goal.getFlags().contains(Flag.values()[i])` (`:186`).
    #[test]
    fn contains_is_the_java_test() {
        let both = Flags::of(&[Flag::Look, Flag::Move]);
        assert!(both.contains(Flag::Look));
        assert!(both.contains(Flag::Move));
        assert!(!both.contains(Flag::Jump));
        assert!(!Flags::NONE.contains(Flag::Move));
    }

    // `:40` : un but par drapeau, donc deux buts sont incompatibles si leurs
    // masques se croisent — et seulement alors.
    #[test]
    fn two_goals_are_incompatible_exactly_when_their_masks_cross() {
        let look_move = Flags::of(&[Flag::Look, Flag::Move]);
        let look = Flags::of(&[Flag::Look]);
        let jump = Flags::of(&[Flag::Jump]);
        assert!(look_move.conflicts_with(look));
        assert!(look.conflicts_with(look_move));
        assert!(!look.conflicts_with(jump));
        assert!(!jump.conflicts_with(Flags::NONE));
        assert!(!Flags::NONE.conflicts_with(Flags::NONE));
    }

    // Le masque d'incompatibilité nommé : quels drapeaux exactement.
    #[test]
    fn the_conflict_mask_names_the_shared_flags() {
        let a = Flags::of(&[Flag::Look, Flag::Move, Flag::Jump]);
        let b = Flags::of(&[Flag::Move, Flag::Target]);
        assert_eq!(a.intersection(b), Flags::of(&[Flag::Move]));
        assert_eq!(a.intersection(b).to_string(), "MOVE");
        assert_eq!(a.intersection(Flags::of(&[Flag::Target])), Flags::NONE);
    }

    // `!currentGoal.getFlags().isEmpty()` (`:209`) : l'ensemble vide est un cas
    // traité à part par le fichier, pas un cas dégénéré.
    #[test]
    fn the_empty_mask_is_the_flagless_goal_of_line_209() {
        assert!(Flags::NONE.is_empty());
        assert_eq!(Flags::NONE.count(), 0);
        assert_eq!(Flags::NONE.to_string(), "-");
        assert_eq!(Flags::NONE.first(), None);
        assert_eq!(Flags::NONE.iter().count(), 0);
        assert!(!Flags::bit(Flag::Move).is_empty());
    }

    // `new ArrayList<>(availableGoals)` de `:207` itère les buts, pas les
    // drapeaux ; `:222` itère les drapeaux du but dans l'ordre de l'`EnumSet`.
    #[test]
    fn iter_is_the_enum_set_order_of_line_222() {
        let all = Flags::ALL;
        assert_eq!(
            all.iter().collect::<Vec<_>>(),
            vec![Flag::Move, Flag::Look, Flag::Jump, Flag::Target]
        );
        let mixed = Flags::of(&[Flag::Target, Flag::Move]);
        assert_eq!(mixed.iter().collect::<Vec<_>>(), vec![Flag::Move, Flag::Target]);
        assert_eq!(mixed.first(), Some(Flag::Move));
    }

    // Le doublon : `EnumSet` l'absorbe (`LookAtEntityInteractGoal.java:17`), le
    // port le nomme au lieu de le taire.
    #[test]
    fn a_repeated_flag_is_refused_by_name() {
        assert_eq!(
            Flags::try_of(&[Flag::Look, Flag::Move, Flag::Look]),
            Err(RepeatedFlag(Flag::Look))
        );
        assert_eq!(
            Flags::try_of(&[Flag::Move, Flag::Move]),
            Err(RepeatedFlag(Flag::Move))
        );
        assert_eq!(
            Flags::try_of(&[Flag::Look, Flag::Move]).map(|flags| flags.to_string()),
            Ok("MOVE|LOOK".to_string())
        );
    }

    // Le compteur de bits sert au rapport : trois drapeaux, trois.
    #[test]
    fn count_counts_the_bits() {
        assert_eq!(Flags::ALL.count(), 4);
        assert_eq!(Flags::of(&[Flag::Jump]).count(), 1);
        assert_eq!(Flags::of(&[Flag::Jump, Flag::Target]).count(), 2);
    }

    // `minus` : ce qu'un but réclame en plus d'un autre, pour un rapport de
    // conflit lisible (« il ne reste que ces drapeaux »).
    #[test]
    fn set_arithmetic_is_consistent() {
        let a = Flags::of(&[Flag::Move, Flag::Look]);
        let b = Flags::of(&[Flag::Look]);
        assert_eq!(a.minus(b), Flags::of(&[Flag::Move]));
        assert_eq!(a.union(b), a);
        assert_eq!(a.minus(a), Flags::NONE);
        let collected: Flags = Flag::ALL.into_iter().collect();
        assert_eq!(collected, Flags::ALL);
    }

    // Les noms Java, tels qu'on les écrit dans un refus.
    #[test]
    fn java_names_are_the_enum_constants() {
        assert_eq!(Flag::Move.java_name(), "Goal.Flag.MOVE");
        assert_eq!(Flag::Target.java_name(), "Goal.Flag.TARGET");
        assert_eq!(Flags::of(&[Flag::Jump]).to_string(), "JUMP");
        assert_eq!(
            Flags::of(&[Flag::Move, Flag::Look, Flag::Target]).to_string(),
            "MOVE|LOOK|TARGET"
        );
    }

    // `of` et `try_of` doivent produire le même masque sur une liste sans doublon :
    // la table (const) et le chargeur (runtime) ne peuvent pas diverger.
    #[test]
    fn const_and_checked_construction_agree() {
        for list in [
            &[][..],
            &[Flag::Move][..],
            &[Flag::Look, Flag::Target][..],
            &[Flag::Target, Flag::Jump, Flag::Move][..],
        ] {
            assert_eq!(Flags::of(list), Flags::try_of(list).unwrap_or(Flags::NONE));
        }
    }

    // Le SDK porte déjà ce masque (`horizon-mod-vocab/src/entity/goals.rs:70-98`) :
    // mêmes bits, mêmes valeurs. Si l'un des deux bouge, ce test casse.
    #[test]
    fn the_mask_is_the_sdk_goal_flags_encoding() {
        assert_eq!(Flags::bit(Flag::Move).bits(), GoalFlags::MOVE.bits());
        assert_eq!(Flags::bit(Flag::Look).bits(), GoalFlags::LOOK.bits());
        assert_eq!(Flags::bit(Flag::Jump).bits(), GoalFlags::JUMP.bits());
        assert_eq!(Flags::bit(Flag::Target).bits(), GoalFlags::TARGET.bits());
        assert_eq!(Flags::ALL.bits(), 0b1111);
        assert_eq!(Flags::NONE.bits(), GoalFlags::NONE.bits());
    }

    // Les seize masques font l'aller-retour par le type du SDK sans rien perdre :
    // `to_goal_flags` est ce qu'un but déclare, `from_goal_flags` ce que le
    // sélecteur en relit.
    #[test]
    fn every_mask_round_trips_through_goal_flags() {
        for bits in 0u8..16 {
            let mine = Flags(bits);
            let sdk = mine.to_goal_flags();
            assert_eq!(sdk.bits(), bits, "masque {bits:04b}");
            assert_eq!(Flags::from_goal_flags(sdk), mine);
        }
    }
}
