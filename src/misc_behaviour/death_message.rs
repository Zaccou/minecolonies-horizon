//! La phrase de mort d'un citoyen : quelle clé pour quelle cause, dans quel ordre
//! les branches sont essayées, et qui nomme le tueur.
//!
//! Java de référence : `core/entity/citizen/CitizenCombatTracker.java` (124 lignes,
//! 310 avec ses deux voisins), installé par `EntityCitizen.java:189` / `:264` et lu
//! par `EntityCitizen.java:1591` (`getCombatTracker().getDeathMessage()`), plus la
//! seconde ligne, celle du journal de l'hôtel de ville
//! (`EntityCitizen.java:1631`, `damageSource.getLocalizedDeathMessage(this)`).
//!
//! **Il y a deux phrases, et elles ne disent pas la même chose.** La première, celle
//! que ce fichier porte d'abord, part aux **managers** de la colonie
//! (`:1591-1614`, `.forManagers()`), et son sujet est *« The Builder Simon »* ou
//! *« Citizen Simon »* selon qu'il avait un métier. La seconde est le texte de
//! l'événement de l'hôtel de ville : elle part de `DamageSource` vanilla, donc son
//! sujet est le nom nu, et Java remplace la **première** occurrence de ce nom par le
//! mot `Citizen` (`:1631`). Sur une chute mortelle les deux divergent : la première
//! passe par [`Kind::FallVariants`] et peut dire `death.fell.assist`, la seconde n'a
//! que la branche par défaut et dit `death.attack.fall`. Un test le vérifie, parce
//! que c'est le genre d'écart qu'un rapport a tendance à lisser.
//!
//! **L'ordre des essais est la règle**, et trois pièges y sont :
//!
//! 1. **`FALL_VARIANTS` sans entrée de chute retombe sur la branche par défaut**, pas
//!    sur `death.fell.killer` (`:60` : la condition exige `fallEntry != null`). Une
//!    chute dont aucune entrée n'est `IS_FALL` produit donc `death.attack.fall`.
//! 2. **Une entrée de chute nommée face à une dernière entrée anonyme donne
//!    `death.fell.assist`**, pas `finish` : le test Java est
//!    `fallMessage != null && !fallMessage.equals(lastMessage)` (`:70`), et
//!    `equals(null)` vaut `false`. Le cas « les deux noms sont égaux » est le seul
//!    qui donne `finish` (`:80-87`).
//! 3. **L'arme lue est celle de l'entité causante, jamais de l'entité directe**
//!    (`:116` : `entity instanceof LivingEntity living ? living.getMainHandItem()`).
//!    Une flèche tirée par un squelette nommé ne peut donc pas produire `.item`.
//!
//! **Ce que le port ne peut pas reproduire ici.** La comparaison des noms se fait sur
//! le texte là où Java compare des `Component` (donc style compris) : deux noms de
//! même texte mais de styles différents seraient égaux pour le port. Et
//! `String.replaceFirst` prend une **expression régulière** : un citoyen nommé `A.B`
//! ne remplace pas la même chose chez Java. Aucune des deux n'est une API manquante ;
//! ce sont deux écarts nommés, [`event_cause`] et [`Blow`] les portent.
//!
//! **`getMostSignificantFall()` n'est pas dans cet arbre.** C'est une méthode privée
//! de `CombatTracker` vanilla que la classe du mod appelle sans la redéfinir ; la
//! règle retenue ([`most_significant_fall`] : plus gros dégât parmi les entrées
//! `IS_FALL` ou `ALWAYS_MOST_SIGNIFICANT_FALL`, la première l'emporte à égalité, puis
//! [`fall_message_entry`] : l'entrée qui **précède** cette chute, ou elle-même quand
//! elle ouvre le journal) vient de la lecture de vanilla 1.20.1, pas d'un fichier de
//! cette machine — voir `RAPPORT.md`.

use crate::jobs::Job;
// Les quatre types viennent du module `text` du SDK, déclaré `pub mod text`
// (`generated/mod_api_exports_root.rs:74`) : seuls `Text` et `TextHover` sont
// ré-exportés à la racine (`:285-286`), `TextClick` et `TextStyle` non.
use mod_api::text::{Text, TextClick, TextHover, TextStyle};

// ---------------------------------------------------------------------------
// Les clés, chacune avec sa ligne
// ---------------------------------------------------------------------------

/// Le sujet quand le citoyen a un métier : `“The %s %s”`, la clé du métier puis son
/// nom (`TranslationConstants.java:450`, `manual_en_us.json:298`).
pub const WORKER_DESC_KEY: &str = "block.blockhuttownhall.messageworkerdesc";

/// Le sujet quand il n'en a pas : `“Citizen %s”` (`TranslationConstants.java:448`,
/// `manual_en_us.json:293`).
pub const CITIZEN_DESC_KEY: &str = "block.blockhuttownhall.messagecitizendeathdesc";

/// Le repli quand le traqueur n'a **aucune** entrée (`CitizenCombatTracker.java:53`).
pub const GENERIC_KEY: &str = "death.attack.generic";

/// Le préfixe de la branche par défaut (`:105`, `:99`).
pub const ATTACK_PREFIX: &str = "death.attack.";

/// Le suffixe quand le tueur est le crédit de mise à mort et non la source
/// (`:111`).
pub const PLAYER_SUFFIX: &str = ".player";

/// Le suffixe quand l'arme du tueur porte un nom (`:118`, `:75`, `:84`).
pub const ITEM_SUFFIX: &str = ".item";

/// Le suffixe de la phrase d'une mort « voulue par le jeu » (`:100`).
pub const MESSAGE_SUFFIX: &str = ".message";

/// Le suffixe du lien cliquable de cette même phrase (`:100`).
pub const LINK_SUFFIX: &str = ".link";

/// `death.fell.killer` : une chute dont personne ne porte le nom (`:89`).
pub const FELL_KILLER_KEY: &str = "death.fell.killer";

/// `death.fell.assist` : la chute a été aidée par quelqu'un d'autre que le dernier
/// (`:76`).
pub const FELL_ASSIST_KEY: &str = "death.fell.assist";

/// `death.fell.finish` : le dernier a fini le travail (`:87`).
pub const FELL_FINISH_KEY: &str = "death.fell.finish";

/// Le repli de `Objects.requireNonNullElse(fallEntry.fallLocation(), FallLocation.GENERIC)`
/// (`:94`) : la clé de la chute générique. Les six autres valeurs de `FallLocation`
/// sont vanilla et **aucune** n'est nommée par le mod ; elles entrent par
/// [`Blow::fall_location`] plutôt que d'être recopiées ici.
pub const GENERIC_FALL_KEY: &str = "death.fell.accident.generic";

/// L'URL du style de la mort « voulue par le jeu » (`:21`).
pub const MCPE_URL: &str = "https://bugs.mojang.com/browse/MCPE-28723";

/// Le texte survolé de ce style (`:22`).
pub const MCPE_HOVER: &str = "MCPE-28723";

/// Le mot qui remplace le nom du citoyen dans le journal de l'hôtel de ville
/// (`EntityCitizen.java:1631`).
pub const EVENT_DESCRIPTION_NAME: &str = "Citizen";

// ---------------------------------------------------------------------------
// Ce que le traqueur reçoit du monde
// ---------------------------------------------------------------------------

/// `DeathMessageType` vanilla, réduit aux valeurs que le mod distingue
/// (`CitizenCombatTracker.java:58`, `:60`, `:97`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: vanilla's enum has three values and the mod names all three
pub enum Kind {
    /// Toute cause ordinaire : la branche par défaut (`:102-121`).
    Default,
    /// `FALL_VARIANTS` : la chute a ses propres phrases (`:60-96`).
    FallVariants,
    /// `INTENTIONAL_GAME_DESIGN` : la phrase renvoie vers un ticket Mojang
    /// (`:97-101`).
    IntentionalGameDesign,
}

/// Une `DamageSource`, réduite aux faits que la phrase lit.
///
/// `attacker` est `getEntity().getDisplayName()` et `direct` est
/// `getDirectEntity().getDisplayName()` (`:106-107`, `:115`). `weapon` est le nom
/// personnalisé de l'objet en main **de l'entité causante** quand elle est vivante
/// (`:116`, `:73`, `:83`) — `None` couvre les trois cas que Java teste d'un coup
/// (`stack.isEmpty() || !stack.hasCustomHoverName() || pas un LivingEntity`).
///
/// `fall_location` est `fallEntry.fallLocation().languageKey()` (`:94`) ; le repli
/// [`GENERIC_FALL_KEY`] est appliqué par [`death_message`], pas ici.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the six facts the three branches read, and nothing else
pub struct Blow<'a> {
    /// `getMsgId()` : `fall`, `mob`, `lava`… (`:105`).
    pub cause: &'a str,
    /// `type().deathMessageType()` (`:58`).
    pub kind: Kind,
    /// `DamageTypeTags.IS_FALL` (`:65`, et le tri de `getMostSignificantFall`).
    pub is_fall: bool,
    /// `DamageTypeTags.ALWAYS_MOST_SIGNIFICANT_FALL` (`:65`).
    pub always_most_significant_fall: bool,
    /// `getEntity().getDisplayName()`, ou `None`.
    pub attacker: Option<&'a str>,
    /// `getDirectEntity().getDisplayName()`, ou `None`.
    pub direct: Option<&'a str>,
    /// Le nom de l'objet en main de `attacker`, s'il est vivant et le nomme.
    pub weapon: Option<&'a str>,
    /// `fallEntry.fallLocation().languageKey()`.
    pub fall_location: Option<&'a str>,
}

/// Une `CombatEntry` : les dégâts qu'elle a faits, et sa source.
///
/// `damage` ne sert qu'à [`most_significant_fall`] ; `float` parce que Java compte
/// en `float` (`CombatEntry.damage()`).
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: Java's entry is (source, damage, fallLocation) and the location
// already rides on the source
pub struct Entry<'a> {
    pub damage: f32,
    pub blow: Blow<'a>,
}

impl<'a> Entry<'a> {
    pub fn new(damage: f32, blow: Blow<'a>) -> Entry<'a> {
        Entry { damage, blow }
    }
}

// ---------------------------------------------------------------------------
// La phrase rendue : une clé et ses arguments
// ---------------------------------------------------------------------------

/// Le style d'un lien : l'URL cliquée et le texte survolé (`:21-22`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two halves of Java's `Style`, both fixed by the class
pub struct Link {
    /// La clé traduite affichée entre crochets (`:100`, `s + ".link"`).
    pub key: String,
    pub url: &'static str,
    pub hover: &'static str,
}

/// Un argument d'une phrase.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the three kinds of argument Java passes to `Component.translatable`
pub enum Arg {
    /// Un texte déjà résolu : un nom, une direction, le nom d'une arme.
    Text(String),
    /// `Component.translatable(key)` : la clé d'un métier (`:41`).
    Key(String),
    /// Une phrase entière imbriquée : le sujet (`:39-48`).
    Line(Box<Line>),
    /// `ComponentUtils.wrapInSquareBrackets(...)` avec le style de la classe
    /// (`:100`).
    Bracketed(Link),
}

/// Une phrase prête à traduire : la clé et ses arguments, dans l'ordre de Java.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: a translatable component is a key and its arguments
pub struct Line {
    pub key: String,
    pub args: Vec<Arg>,
}

impl Line {
    pub fn new(key: impl Into<String>) -> Line {
        Line {
            key: key.into(),
            args: Vec::new(),
        }
    }

    pub fn with(key: impl Into<String>, args: Vec<Arg>) -> Line {
        Line {
            key: key.into(),
            args,
        }
    }

    /// `Component.translatable(key, arguments)` — la composante que Java envoie.
    ///
    /// Aucune règle ici, seulement la traduction : la clé et les arguments sont
    /// déjà décidés par [`death_message`], et `Text::translate` garde la clé
    /// **non résolue** (`crates/horizon-mod-vocab/src/text/mod.rs:220-227`), ce qui
    /// est exactement ce que fait `Component.translatable`.
    pub fn to_text(&self) -> Text {
        Text::translate(
            self.key.clone(),
            self.args.iter().map(Arg::to_text).collect(),
        )
    }
}

impl Arg {
    /// La composante d'un argument.
    pub fn to_text(&self) -> Text {
        match self {
            Arg::Text(value) => Text::literal(value.clone()),
            Arg::Key(key) => Text::translate(key.clone(), Vec::new()),
            Arg::Line(line) => line.to_text(),
            Arg::Bracketed(link) => link.to_text(),
        }
    }
}

impl Link {
    /// `ComponentUtils.wrapInSquareBrackets(Component.translatable(key)).withStyle(STYLE)`
    /// (`CitizenCombatTracker.java:100`) : les crochets, puis la clé, puis le style
    /// cliquable et survolable (`:20-22`).
    ///
    /// `ComponentUtils.wrapInSquareBrackets(c)` est `literal("[").append(c).append("]")`,
    /// ce que `Text::literal("[").append(...).append(...)` écrit ici.
    pub fn to_text(&self) -> Text {
        let mut style = TextStyle::default();
        style.click = Some(TextClick::OpenUrl(self.url.to_owned()));
        style.hover = Some(TextHover::Text(Box::new(Text::literal(self.hover))));
        let link = Text::translate(self.key.clone(), Vec::new()).with_style(style);
        Text::literal("[").append(link).append(Text::literal("]"))
    }
}

/// Le sujet de la phrase (`:35-49`) : *le métier et le nom* s'il en a un, *le nom*
/// seul sinon.
///
/// L'ordre des deux arguments de [`WORKER_DESC_KEY`] est celui de Java : le métier
/// d'abord, le nom ensuite — la phrase anglaise est `“The %s %s”`.
pub fn name_component(citizen: &str, job: Option<Job>) -> Line {
    match job {
        Some(job) => Line::with(
            WORKER_DESC_KEY,
            vec![
                Arg::Key(job.translation_key()),
                Arg::Text(citizen.to_owned()),
            ],
        ),
        None => Line::with(CITIZEN_DESC_KEY, vec![Arg::Text(citizen.to_owned())]),
    }
}

/// `CombatTracker.getMostSignificantFall()`, première moitié : la chute la plus
/// lourde, la première l'emporte à égalité (la comparaison de vanilla est `damage() >`).
/// Une entrée est candidate par `IS_FALL` **ou** par `ALWAYS_MOST_SIGNIFICANT_FALL`.
/// Ce que la fonction vanilla rend n'est pas cette entrée mais celle d'avant, voir
/// [`fall_message_entry`].
///
/// **Voir la note du module** : la méthode est privée dans `CombatTracker` et
/// absente de cet arbre ; la règle ci-dessus est celle de vanilla 1.20.1.
pub fn most_significant_fall<'e, 'a>(entries: &'e [Entry<'a>]) -> Option<&'e Entry<'a>> {
    let mut best: Option<&Entry<'a>> = None;
    for entry in entries {
        // `IS_FALL` ou `ALWAYS_MOST_SIGNIFICANT_FALL` : le second tag rend une entrée
        // candidate sans le premier (`CitizenCombatTracker.java:65`).
        if !entry.blow.is_fall && !entry.blow.always_most_significant_fall {
            continue;
        }
        match best {
            Some(current) if entry.damage <= current.damage => {}
            _ => best = Some(entry),
        }
    }
    best
}

/// L'entrée que `CombatTracker#getFallMessage` décrit vraiment (`:70-90`) : celle
/// qui **précède** la chute la plus lourde, puisqu'elle nomme le pousseur et porte
/// son arme ; quand la chute est la première entrée, rien ne la précède et elle se
/// décrit elle-même, ce qui sort par la phrase du lieu (`:65`).
///
/// C'est la forme de `getMostSignificantFall()` en 1.20.1 : elle retient la chute
/// et rend celle d'avant. La source du mod le prouve : le
/// `!is(IS_FALL) && !is(ALWAYS_MOST_SIGNIFICANT_FALL)` de `:65` serait toujours faux
/// si la fonction rendait l'entrée taguée elle-même, et les branches `assist`/
/// `finish` de `:70-90` ne seraient jamais atteintes.
fn fall_message_entry<'e, 'a>(entries: &'e [Entry<'a>], fall: &'e Entry<'a>) -> &'e Entry<'a> {
    let index = entries
        .iter()
        .position(|entry| std::ptr::eq(entry as *const Entry<'a>, fall as *const Entry<'a>))
        .unwrap_or(0);
    if index == 0 {
        fall
    } else {
        &entries[index - 1]
    }
}

/// `CitizenCombatTracker.getDeathMessage()` (`:33-123`), du point de vue de ses
/// faits.
///
/// `kill_credit` est `citizen.getKillCredit()` (`:110`) : le vivant à créditer quand
/// la source ne porte ni entité ni entité directe. Il n'est lu que dans ce cas.
pub fn death_message(
    citizen: &str,
    job: Option<Job>,
    kill_credit: Option<&str>,
    entries: &[Entry<'_>],
) -> Line {
    let name = Arg::Line(Box::new(name_component(citizen, job)));

    // `:51-54` : aucune entrée, aucune cause.
    let Some(last) = entries.last() else {
        return Line::with(GENERIC_KEY, vec![name]);
    };

    match last.blow.kind {
        // `:60-96` : `FALL_VARIANTS` **et** une entrée de chute, sinon on tombe dans
        // la branche par défaut du bas — pas dans `death.fell.killer`.
        Kind::FallVariants => match most_significant_fall(entries) {
            Some(fall) => fell_message(name, fall_message_entry(entries, fall), last),
            None => attack_message(name, last.blow, kill_credit),
        },
        // `:97-101`.
        Kind::IntentionalGameDesign => {
            let base = format!("{}{}", ATTACK_PREFIX, last.blow.cause);
            Line::with(
                format!("{}{}", base, MESSAGE_SUFFIX),
                vec![
                    name,
                    Arg::Bracketed(Link {
                        key: format!("{}{}", base, LINK_SUFFIX),
                        url: MCPE_URL,
                        hover: MCPE_HOVER,
                    }),
                ],
            )
        }
        // `:102-121`, et le cas vide de `:51` déjà rendu plus haut.
        Kind::Default => attack_message(name, last.blow, kill_credit),
    }
}

/// La branche de chute, `CombatTracker.getFallMessage` telle que la classe du mod
/// l'écrit en clair (`:60-96`).
fn fell_message(name: Arg, fall: &Entry<'_>, last: &Entry<'_>) -> Line {
    let fall_source = fall.blow;
    // `:65` : une chute « pure » (ou marquée comme toujours la plus significative)
    // donne la phrase du lieu de chute, et rien d'autre.
    if fall_source.is_fall || fall_source.always_most_significant_fall {
        return Line::with(
            fall_source.fall_location.unwrap_or(GENERIC_FALL_KEY),
            vec![name],
        );
    }

    let fall_name = fall_source.attacker;
    let last_name = last.blow.attacker;
    // L'ordre de ces cas est celui des deux `if` de `:70-90`, `equals(null)`
    // compris : une chute nommée face à une dernière entrée anonyme est une **aide**,
    // parce que `fallMessage.equals(null)` vaut `false`.
    let (assisted, who) = match (fall_name, last_name) {
        (Some(f), Some(l)) if f == l => (false, f),
        (Some(f), _) => (true, f),
        (None, Some(l)) => (false, l),
        (None, None) => return Line::with(FELL_KILLER_KEY, vec![name]),
    };
    let (base, weapon) = if assisted {
        (FELL_ASSIST_KEY, fall_source.weapon)
    } else {
        (FELL_FINISH_KEY, last.blow.weapon)
    };
    Line::with(base_with_item(base, weapon), item_args(name, who, weapon))
}

/// La branche par défaut, `DamageSource#getLocalizedDeathMessage` écrite en clair
/// (`:104-120`).
fn attack_message(name: Arg, blow: Blow<'_>, kill_credit: Option<&str>) -> Line {
    let key = format!("{}{}", ATTACK_PREFIX, blow.cause);
    // `:108` : ni entité ni entité directe, la source ne nomme personne.
    let Some(who) = blow.attacker.or(blow.direct) else {
        return match kill_credit {
            Some(killer) => Line::with(
                format!("{}{}", key, PLAYER_SUFFIX),
                vec![name, Arg::Text(killer.to_owned())],
            ),
            None => Line::with(key, vec![name]),
        };
    };
    Line::with(
        base_with_item(&key, blow.weapon),
        item_args(name, who, blow.weapon),
    )
}

/// `key` ou `key + ".item"` selon que l'arme porte un nom (`:117-119`, `:74-75`,
/// `:84-87`).
fn base_with_item(base: &str, weapon: Option<&str>) -> String {
    match weapon {
        Some(_) => format!("{}{}", base, ITEM_SUFFIX),
        None => base.to_owned(),
    }
}

/// Les arguments d'une phrase qui nomme quelqu'un : le sujet, le nom, et l'arme
/// quand elle en a un (`:118-119`).
fn item_args(name: Arg, who: &str, weapon: Option<&str>) -> Vec<Arg> {
    let mut args = vec![name, Arg::Text(who.to_owned())];
    if let Some(weapon) = weapon {
        args.push(Arg::Text(weapon.to_owned()));
    }
    args
}

// ---------------------------------------------------------------------------
// La seconde ligne : le journal de l'hôtel de ville
// ---------------------------------------------------------------------------

/// `DamageSource#getLocalizedDeathMessage(victim)` : la phrase vanilla, sans les
/// trois branches de [`death_message`].
///
/// C'est la source de `EntityCitizen.java:1631`, et c'est pourquoi le journal peut
/// dire `death.attack.fall` là où la phrase des managers dit `death.fell.assist`.
/// Le sujet y est le **nom nu** (`victim.getDisplayName()`), pas le sujet composé.
pub fn localized_death_message(victim: &str, blow: &Blow<'_>, kill_credit: Option<&str>) -> Line {
    let name = Arg::Text(victim.to_owned());
    attack_message(name, *blow, kill_credit)
}

/// `Component.literal(...).getString().replaceFirst(displayName, "Citizen")`
/// (`EntityCitizen.java:1631`).
///
/// **Écart nommé** : `replaceFirst` prend une expression régulière, le port remplace
/// littéralement la première occurrence. Un nom qui contient `.`, `(` ou `$` se
/// comporte donc autrement — et Java peut lever `PatternSyntaxException`, ce que le
/// port ne peut pas. Aucun `web` d'expression régulière n'est disponible dans ce
/// crate, et en ajouter un pour cette ligne serait disproportionné.
pub fn event_cause(resolved: &str, victim: &str) -> String {
    resolved.replacen(victim, EVENT_DESCRIPTION_NAME, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une source ordinaire : personne ne la porte.
    fn anonymous(cause: &'static str) -> Blow<'static> {
        Blow {
            cause,
            kind: Kind::Default,
            is_fall: false,
            always_most_significant_fall: false,
            attacker: None,
            direct: None,
            weapon: None,
            fall_location: None,
        }
    }

    /// Une source ordinaire portée par une entité, sans arme nommée.
    fn by(cause: &'static str, who: &'static str) -> Blow<'static> {
        Blow {
            attacker: Some(who),
            ..anonymous(cause)
        }
    }

    /// Le sujet « The Builder Simon ».
    fn worker() -> Arg {
        Arg::Line(Box::new(name_component("Simon", Some(Job::Builder))))
    }

    /// Le sujet « Citizen Simon ».
    fn citizen() -> Arg {
        Arg::Line(Box::new(name_component("Simon", None)))
    }

    fn text(value: &str) -> Arg {
        Arg::Text(value.to_owned())
    }

    #[test]
    fn the_subject_names_the_job_first_then_the_citizen() {
        assert_eq!(
            name_component("Simon", Some(Job::Builder)),
            Line::with(
                "block.blockhuttownhall.messageworkerdesc",
                vec![Arg::Key("com.minecolonies.job.builder".to_owned()), text("Simon")]
            ),
            "`:39-43` : le métier est le premier `%s`, le nom le second"
        );
        assert_eq!(
            name_component("Simon", None),
            Line::with(
                "block.blockhuttownhall.messagecitizendeathdesc",
                vec![text("Simon")]
            ),
            "`:46-48` : sans métier, une seule place"
        );
    }

    #[test]
    fn a_citizen_with_no_combat_entry_dies_of_the_generic_cause() {
        assert_eq!(
            death_message("Simon", Some(Job::Builder), None, &[]),
            Line::with("death.attack.generic", vec![worker()]),
            "`:51-54` : `entries.isEmpty()` avant tout le reste"
        );
    }

    #[test]
    fn a_named_killer_is_named_and_an_unnamed_one_is_not() {
        let entries = [Entry::new(4.0, by("mob", "Zombie"))];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with("death.attack.mob", vec![citizen(), text("Zombie")]),
            "`:105-119` : la clé est le préfixe et la cause, le tueur est le second argument"
        );
    }

    #[test]
    fn a_named_weapon_adds_the_item_key_and_a_third_argument() {
        let blow = Blow {
            weapon: Some("Doom Bringer"),
            ..by("mob", "Zombie")
        };
        let entries = [Entry::new(9.0, blow)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with(
                "death.attack.mob.item",
                vec![citizen(), text("Zombie"), text("Doom Bringer")]
            ),
            "`:117-119` : `!stack.isEmpty() && stack.hasCustomHoverName()"
        );
    }

    #[test]
    fn the_direct_entity_names_the_killer_when_the_source_has_no_entity() {
        let blow = Blow {
            direct: Some("Arrow"),
            ..anonymous("arrow")
        };
        let entries = [Entry::new(6.0, blow)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with("death.attack.arrow", vec![citizen(), text("Arrow")]),
            "`:115` : `entity == null ? directEntity.getDisplayName() : ...`"
        );
    }

    #[test]
    fn the_kill_credit_is_read_only_when_the_source_names_nobody() {
        let entries = [Entry::new(7.0, anonymous("lava"))];
        assert_eq!(
            death_message("Simon", None, Some("Player"), &entries),
            Line::with("death.attack.lava.player", vec![citizen(), text("Player")]),
            "`:110-111` : le crédit de mise à mort remplace l'entité absente"
        );
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with("death.attack.lava", vec![citizen()]),
            "`:111` : sans crédit, la phrase reste sans tueur"
        );
    }

    #[test]
    fn the_weapon_comes_from_the_causing_entity_never_from_the_direct_one() {
        // Un squelette nommé qui tire une flèche : `getEntity()` est le squelette,
        // `getDirectEntity()` la flèche. Java lit l'objet en main de `entity`, donc
        // du squelette — c'est le squelette qui est nommé, pas la flèche.
        let blow = Blow {
            direct: Some("Arrow"),
            ..by("arrow", "Skeleton")
        };
        let entries = [Entry::new(5.0, blow)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with("death.attack.arrow", vec![citizen(), text("Skeleton")]),
            "`:115-116` : le nom vient de `entity`, l'arme aussi"
        );
    }

    #[test]
    fn a_fall_without_a_fall_entry_falls_through_to_the_ordinary_branch() {
        // Le piège de `:60` : `FALL_VARIANTS` seul ne suffit pas, il faut aussi une
        // entrée `IS_FALL`. Ici il n'y en a aucune.
        let blow = Blow {
            kind: Kind::FallVariants,
            ..by("fall", "Zombie")
        };
        let entries = [Entry::new(3.0, blow)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with("death.attack.fall", vec![citizen(), text("Zombie")]),
            "`death.fell.killer` n'est **pas** atteint sans entrée de chute"
        );
    }

    #[test]
    fn a_real_fall_lists_the_fall_location_and_the_generic_one_is_the_fallback() {
        let blow = Blow {
            kind: Kind::FallVariants,
            is_fall: true,
            ..anonymous("fall")
        };
        let entries = [Entry::new(11.0, blow)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with("death.fell.accident.generic", vec![citizen()]),
            "`:94` : `requireNonNullElse(fallLocation(), GENERIC).languageKey()`"
        );

        let on_a_ladder = Blow {
            fall_location: Some("death.fell.accident.ladder"),
            ..blow
        };
        let entries = [Entry::new(11.0, on_a_ladder)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with("death.fell.accident.ladder", vec![citizen()]),
            "la clé du lieu entre par le fait, elle n'est pas recopiée ici"
        );
    }

    #[test]
    fn an_always_most_significant_fall_takes_the_location_branch_too() {
        let blow = Blow {
            kind: Kind::FallVariants,
            always_most_significant_fall: true,
            ..anonymous("fall")
        };
        let entries = [Entry::new(2.0, blow)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with("death.fell.accident.generic", vec![citizen()]),
            "`:65` : `!is(IS_FALL) && !is(ALWAYS_MOST_SIGNIFICANT_FALL)`, donc ici on sort par le `else`"
        );
    }

    #[test]
    fn a_named_fall_and_the_same_last_name_end_the_message_with_finish() {
        // La chute mortelle est la **dernière** entrée : c'est elle que `IS_FALL`
        // marque (`:65`), et c'est l'entrée qui la précède que `getFallMessage`
        // décrit. Sans le fait, aucune chute n'est retenue et la branche se tait.
        let fall = Blow {
            kind: Kind::FallVariants,
            attacker: Some("Zombie"),
            ..anonymous("fall")
        };
        let last = Blow {
            kind: Kind::FallVariants,
            is_fall: true,
            attacker: Some("Zombie"),
            ..anonymous("fall")
        };
        let entries = [Entry::new(5.0, fall), Entry::new(3.0, last)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with("death.fell.finish", vec![citizen(), text("Zombie")]),
            "`:70-87` : les deux noms égaux, donc `finish`"
        );
    }

    #[test]
    fn a_named_fall_against_an_anonymous_last_entry_is_an_assist_not_a_finish() {
        // Le piège de `equals(null)` : `fallMessage != null && !fallMessage.equals(null)`
        // est vrai, donc `death.fell.assist` — jamais `finish`.
        let fall = Blow {
            kind: Kind::FallVariants,
            attacker: Some("Zombie"),
            ..anonymous("fall")
        };
        let last = Blow {
            kind: Kind::FallVariants,
            is_fall: true,
            ..anonymous("fall")
        };
        let entries = [Entry::new(5.0, fall), Entry::new(3.0, last)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with("death.fell.assist", vec![citizen(), text("Zombie")]),
            "`:70-76` : le nom de la chute suffit, l'absence de nom en face n'y change rien"
        );
    }

    #[test]
    fn a_fall_nobody_is_named_in_ends_with_killer() {
        let fall = Blow {
            kind: Kind::FallVariants,
            ..anonymous("fall")
        };
        let last = Blow {
            kind: Kind::FallVariants,
            is_fall: true,
            ..anonymous("fall")
        };
        let entries = [Entry::new(5.0, fall), Entry::new(3.0, last)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with("death.fell.killer", vec![citizen()]),
            "`:89` : aucun nom des deux côtés"
        );
    }

    #[test]
    fn the_weapon_of_an_assisted_fall_is_the_fall_entrys_and_of_a_finished_one_the_lasts() {
        let fall = Blow {
            kind: Kind::FallVariants,
            attacker: Some("Zombie"),
            weapon: Some("Shovel"),
            ..anonymous("fall")
        };
        let last = Blow {
            kind: Kind::FallVariants,
            is_fall: true,
            attacker: Some("Skeleton"),
            weapon: Some("Bow"),
            ..anonymous("fall")
        };
        let entries = [Entry::new(5.0, fall), Entry::new(3.0, last)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with(
                "death.fell.assist.item",
                vec![citizen(), text("Zombie"), text("Shovel")]
            ),
            "`:73` : l'objet lu est celui de l'entité de la **chute**"
        );

        // La même chute deux fois : seule la seconde, mortelle, porte `IS_FALL`.
        let fatal = Blow {
            is_fall: true,
            ..fall
        };
        let entries = [Entry::new(5.0, fall), Entry::new(3.0, fatal)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with(
                "death.fell.finish.item",
                vec![citizen(), text("Zombie"), text("Shovel")]
            ),
            "`:83` : et celui de la **dernière** entrée quand le nom est le même"
        );
    }

    #[test]
    fn the_most_significant_fall_is_the_worst_one_and_the_first_wins_a_tie() {
        let light = Blow {
            is_fall: true,
            ..by("fall", "Light")
        };
        let heavy = Blow {
            is_fall: true,
            ..by("fall", "Heavy")
        };
        let other = Blow {
            is_fall: true,
            ..by("fall", "Other")
        };
        let entries = [
            Entry::new(2.0, light),
            Entry::new(9.0, heavy),
            Entry::new(9.0, other),
            Entry::new(50.0, by("mob", "Zombie")),
        ];
        assert_eq!(
            most_significant_fall(&entries).map(|entry| entry.blow.attacker),
            Some(Some("Heavy")),
            "le plus gros dégât de chute, et la première entrée à égalité"
        );
        assert_eq!(most_significant_fall(&entries[3..]), None, "une entrée sans chute ne compte pas");
    }

    #[test]
    fn an_intentional_game_design_death_carries_a_bracketed_mojang_link() {
        let blow = Blow {
            kind: Kind::IntentionalGameDesign,
            ..by("bad_respawn_point", "Zombie")
        };
        let entries = [Entry::new(3.0, blow)];
        assert_eq!(
            death_message("Simon", None, None, &entries),
            Line::with(
                "death.attack.bad_respawn_point.message",
                vec![
                    citizen(),
                    Arg::Bracketed(Link {
                        key: "death.attack.bad_respawn_point.link".to_owned(),
                        url: "https://bugs.mojang.com/browse/MCPE-28723",
                        hover: "MCPE-28723",
                    }),
                ]
            ),
            "`:97-101` : `.message` et `.link`, le lien entre crochets porte le style"
        );
    }

    #[test]
    fn the_town_hall_describes_the_same_death_with_the_vanilla_branch_only() {
        // Une chute que la phrase des managers dirait `death.fell.assist`.
        let fall = Blow {
            kind: Kind::FallVariants,
            attacker: Some("Zombie"),
            ..anonymous("fall")
        };
        let last = Blow {
            kind: Kind::FallVariants,
            is_fall: true,
            ..anonymous("fall")
        };
        let entries = [Entry::new(5.0, fall), Entry::new(3.0, last)];
        let tracker = death_message("Simon", None, None, &entries);
        assert_eq!(tracker.key, "death.fell.assist");

        let journal = localized_death_message("Simon", &entries[1].blow, None);
        assert_eq!(
            journal,
            Line::with("death.attack.fall", vec![text("Simon")]),
            "`EntityCitizen.java:1631` passe par `DamageSource`, qui n'a pas la branche de chute"
        );
        assert_ne!(tracker.key, journal.key, "les deux phrases divergent, et c'est Java");
    }

    #[test]
    fn the_line_becomes_a_translatable_component_with_the_link_still_attached() {
        let blow = Blow {
            kind: Kind::IntentionalGameDesign,
            ..by("bad_respawn_point", "Zombie")
        };
        let entries = [Entry::new(3.0, blow)];
        let line = death_message("Simon", Some(Job::Builder), None, &entries);
        let rendered = format!("{:?}", line.to_text());
        assert!(
            rendered.contains("death.attack.bad_respawn_point.message"),
            "la clé reste non résolue dans la composante (`Text::translate`)"
        );
        assert!(
            rendered.contains("death.attack.bad_respawn_point.link"),
            "le lien est un composant enfant, pas une chaîne fondue"
        );
        assert!(
            rendered.contains("https://bugs.mojang.com/browse/MCPE-28723"),
            "`:21` : l'URL du clic traverse jusqu'à `TextClick::OpenUrl`"
        );
        assert!(
            rendered.contains("MCPE-28723"),
            "`:22` : le texte survolé aussi (`TextHover::Text`)"
        );
    }

    #[test]
    fn the_town_hall_line_replaces_the_first_occurrence_of_the_name_only() {
        assert_eq!(
            event_cause("Simon was slain by Simon's own trap", "Simon"),
            "Citizen was slain by Simon's own trap",
            "`replaceFirst` : une seule occurrence (`EntityCitizen.java:1631`)"
        );
        assert_eq!(
            event_cause("Simon fell from a high place", "Other"),
            "Simon fell from a high place",
            "un nom absent ne change rien"
        );
    }
}
