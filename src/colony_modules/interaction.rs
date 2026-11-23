//! Le registre des réponses d'interaction : sept clés de type, six classes qui les
//! produisent, et ce que Java fait d'une clé qu'il ne connaît pas.
//!
//! Java : `api/colony/interactionhandling/registry/InteractionResponseHandlerEntry.java`
//! (83 lignes), `.../IInteractionResponseHandlerDataManager.java` (30), plus
//! `ModInteractionResponseHandlers.java:16-22` (les sept ids),
//! `apiimp/initializer/ModInteractionsInitializer.java:21-54` (les sept enregistrements)
//! et `InteractionResponseHandlerManager.java:22-48` (le repli et l'inconnu).
//!
//! **Le type est un chemin.** `createFrom` reconstruit la clé par
//! `new ResourceLocation(MOD_ID, tag)` (`:26`) : le namespace est imposé, le tag est un
//! chemin, et un tag qui contient `:` n'est pas un identifiant plein — c'est une
//! `ResourceLocationException` ([`Refusal::NotAPath`]).
//!
//! **Une clé inconnue lève une NPE, elle n'est pas signalée.** `getValue(handlerType)`
//! rend `null` et `:28` le déréférence : le message « Unknown Interaction type » de `:44`
//! n'est **jamais** atteint par une clé inconnue, et le `if (handler != null)` de `:29` est
//! du code mort pour ce cas. Le port nomme ([`Refusal::UnknownType`]).
//!
//! **Sept clés, six classes.** `simplenotification` est enregistrée avec
//! `StandardInteraction::new` (`:26-29`) alors que `SimpleNotificationInteraction` répond
//! `simplenotification` à `getType()` (`:66-69`) et est instanciée deux fois
//! (`CitizenSleepHandler.java:274`, `ItemAssistantHammer.java:365`) : une notification
//! sauvegardée se relit en interaction standard, et son champ `active` (`:23`, jamais
//! sérialisé) repart à `true`.

use std::fmt;

macro_rules! type_keys {
    ($($variant:ident => $path:literal,)*) => {
        /// L'id de registre d'un `InteractionResponseHandlerEntry`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum TypeKey { $($variant,)* }

        impl TypeKey {
            pub const ALL: &'static [TypeKey] = &[$(TypeKey::$variant,)*];
            /// `getPath()` (`:21`, `:26`...).
            pub fn path(self) -> &'static str {
                match self { $(TypeKey::$variant => $path,)* }
            }
            pub fn from_path(text: &str) -> Option<TypeKey> {
                match text { $($path => Some(TypeKey::$variant),)* _ => None }
            }
        }
    };
}

type_keys! {
    Standard => "standard",
    SimpleNotification => "simplenotification",
    Pos => "pos",
    Request => "request",
    Recruitment => "recruitment",
    Quest => "quest",
    QuestAction => "questaction",
}

/// Le namespace que `Constants.MOD_ID` impose : un tag de sauvegarde est un chemin
/// **dans** `minecolonies` (`InteractionResponseHandlerManager.java:26`).
pub const NAMESPACE: &str = "minecolonies";

impl fmt::Display for TypeKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{NAMESPACE}:{}", self.path())
    }
}

/// Les classes qui produisent une entrée : `getProducer()` (`InteractionResponseHandlerEntry.java:71-74`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Handler {
    Standard,
    PosBased,
    RequestBased,
    Recruitment,
    QuestDialogue,
    QuestDelivery,
    /// Déclarée, instanciée, **jamais enregistrée**.
    SimpleNotification,
}

impl Handler {
    /// Le nom simple de la classe Java.
    pub fn class(self) -> &'static str {
        match self {
            Handler::Standard => "StandardInteraction",
            Handler::PosBased => "PosBasedInteraction",
            Handler::RequestBased => "RequestBasedInteraction",
            Handler::Recruitment => "RecruitmentInteraction",
            Handler::QuestDialogue => "QuestDialogueInteraction",
            Handler::QuestDelivery => "QuestDeliveryInteraction",
            Handler::SimpleNotification => "SimpleNotificationInteraction",
        }
    }

    /// `getType()` : la clé que cette classe écrit dans sa sauvegarde
    /// (`AbstractInteractionResponseHandler.java:118`).
    pub fn type_key(self) -> TypeKey {
        match self {
            Handler::Standard => TypeKey::Standard,
            Handler::PosBased => TypeKey::Pos,
            Handler::RequestBased => TypeKey::Request,
            Handler::Recruitment => TypeKey::Recruitment,
            Handler::QuestDialogue => TypeKey::Quest,
            Handler::QuestDelivery => TypeKey::QuestAction,
            Handler::SimpleNotification => TypeKey::SimpleNotification,
        }
    }
}

/// Les quatre réponses de `StandardInteraction.java:27-30`, dans l'ordre du
/// `LinkedHashMap` (`AbstractInteractionResponseHandler.java:35`, `:44-47`).
pub const STANDARD_RESPONSES: [&str; 4] = [
    "com.minecolonies.coremod.gui.chat.okay",
    "com.minecolonies.coremod.gui.chat.ignore",
    "com.minecolonies.coremod.gui.chat.remindmelater",
    "com.minecolonies.coremod.gui.chat.skipchitchat",
];

/// D'où viennent les réponses d'une entrée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Responses {
    /// Les quatre de `StandardInteraction` — y compris pour `simplenotification`, que
    /// l'enregistrement fabrique avec `StandardInteraction::new` (`:26-29`).
    Standard,
    /// Les tuples du constructeur de la classe : le registre ne les connaît pas.
    Built,
}

impl Responses {
    pub fn labels(self) -> &'static [&'static str] {
        match self {
            Responses::Standard => &STANDARD_RESPONSES,
            Responses::Built => &[],
        }
    }
}

/// Une entrée de registre : la clé, la classe, ses réponses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub key: TypeKey,
    pub handler: Handler,
    pub responses: Responses,
    /// `fichier.java:ligne` de l'enregistrement.
    pub source: &'static str,
}

impl Entry {
    /// `getResponseResult(response)` (`AbstractInteractionResponseHandler.java:78-82`).
    /// Les sept entrées répondent `null` : les quatre réponses standard sont quatre
    /// `Tuple<>(…, null)` (`StandardInteraction.java:33-36`), et `getOrDefault` rend le
    /// **même** `null` pour un libellé absent — le contrat ne distingue donc pas « présente
    /// et sans suite » de « absente », et `Option` est la signature exacte.
    pub fn next_inquiry(&self, _label: &str) -> Option<&'static str> {
        None
    }

    /// `getPossibleResponses()` (`:98-101`).
    pub fn possible_responses(&self) -> &'static [&'static str] {
        self.responses.labels()
    }
}

/// Les sept entrées de `ModInteractionsInitializer`, dans son ordre.
pub const ENTRIES: &[Entry] = &[
    Entry { key: TypeKey::Standard, handler: Handler::Standard, responses: Responses::Standard,
            source: "apiimp/initializer/ModInteractionsInitializer.java:21-24" },
    // La divergence : l'id `simplenotification`, la classe `StandardInteraction`.
    Entry { key: TypeKey::SimpleNotification, handler: Handler::Standard, responses: Responses::Standard,
            source: "apiimp/initializer/ModInteractionsInitializer.java:26-29" },
    Entry { key: TypeKey::Pos, handler: Handler::PosBased, responses: Responses::Built,
            source: "apiimp/initializer/ModInteractionsInitializer.java:31-34" },
    Entry { key: TypeKey::Request, handler: Handler::RequestBased, responses: Responses::Built,
            source: "apiimp/initializer/ModInteractionsInitializer.java:36-39" },
    Entry { key: TypeKey::Recruitment, handler: Handler::Recruitment, responses: Responses::Built,
            source: "apiimp/initializer/ModInteractionsInitializer.java:41-44" },
    Entry { key: TypeKey::Quest, handler: Handler::QuestDialogue, responses: Responses::Built,
            source: "apiimp/initializer/ModInteractionsInitializer.java:46-49" },
    Entry { key: TypeKey::QuestAction, handler: Handler::QuestDelivery, responses: Responses::Built,
            source: "apiimp/initializer/ModInteractionsInitializer.java:51-54" },
];

/// Pourquoi le registre a dit non, nommé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Deux entrées pour une clé. `BuildingEntry.java:216-221` lève pour les modules ;
    /// un `DeferredRegister` d'interactions, lui, remplace en silence.
    DuplicateType { key: TypeKey },
    /// Voir l'en-tête : Java lève une `NullPointerException`.
    UnknownType { tag: String },
    /// Le tag contient `:` ou est vide : ce n'est pas un chemin.
    NotAPath { tag: String },
    /// `Builder.createEntry()` sans producteur (`:58-59`, `Validate.notNull`).
    MissingProducer,
    /// `Builder.createEntry()` sans nom de registre (`:60-61`).
    MissingName,
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::DuplicateType { .. } => "interactions.refusal.duplicate_type",
            Refusal::UnknownType { .. } => "interactions.refusal.unknown_type",
            Refusal::NotAPath { .. } => "interactions.refusal.not_a_path",
            Refusal::MissingProducer => "interactions.refusal.missing_producer",
            Refusal::MissingName => "interactions.refusal.missing_name",
        }
    }
}

/// Le registre : les entrées déclarées, et la résolution d'un tag de sauvegarde.
#[derive(Clone, Debug)]
pub struct Registry {
    entries: Vec<Entry>,
}

impl Registry {
    /// Le registre tel que le mod l'enregistre. Pas de repli silencieux : c'est
    /// `a_duplicate_key_is_refused_at_registration` qui valide [`ENTRIES`].
    pub fn declared() -> Registry {
        Registry { entries: ENTRIES.to_vec() }
    }

    /// Un registre d'un jeu d'entrées, refusé sur deux fois la même clé.
    pub fn of(entries: &'static [Entry]) -> Result<Registry, Refusal> {
        let mut held: Vec<Entry> = Vec::with_capacity(entries.len());
        for entry in entries {
            if held.iter().any(|known| known.key == entry.key) {
                return Err(Refusal::DuplicateType { key: entry.key });
            }
            held.push(*entry);
        }
        Ok(Registry { entries: held })
    }

    /// `getValue(key)` : `None` quand la clé n'est pas enregistrée, là où Forge rend `null`.
    pub fn get(&self, key: TypeKey) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.key == key)
    }

    pub fn lookup(&self, key: TypeKey) -> Result<&Entry, Refusal> {
        self.get(key)
            .ok_or_else(|| Refusal::UnknownType { tag: key.path().to_owned() })
    }

    pub fn handler(&self, key: TypeKey) -> Result<Handler, Refusal> {
        Ok(self.lookup(key)?.handler)
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// `createFrom` (`:24-47`) réduit à sa décision : quelle entrée charge-t-on pour ce
    /// tag ? `None` veut dire « le compound n'a pas `TAG_HANDLER_TYPE` », pas « tag vide ».
    pub fn create_from(&self, tag: Option<&str>) -> Result<&Entry, Refusal> {
        let Some(tag) = tag else {
            // `:24-27` : sans tag, standard — le repli est voulu.
            return self.lookup(TypeKey::Standard);
        };
        if tag.is_empty() || tag.contains(':') {
            return Err(Refusal::NotAPath { tag: tag.to_owned() });
        }
        let key = TypeKey::from_path(tag)
            .ok_or_else(|| Refusal::UnknownType { tag: tag.to_owned() })?;
        self.lookup(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_keys_in_the_javas_order_and_each_one_reads_back() {
        assert_eq!(TypeKey::ALL.len(), 7);
        let paths: Vec<&str> = TypeKey::ALL.iter().map(|key| key.path()).collect();
        assert_eq!(
            paths,
            vec![
                "standard", "simplenotification", "pos", "request", "recruitment", "quest",
                "questaction"
            ]
        );
        for key in TypeKey::ALL {
            assert_eq!(TypeKey::from_path(key.path()), Some(*key));
            assert!(!key.path().contains(':'), "un chemin ne porte pas son namespace");
            assert_eq!(key.to_string(), format!("minecolonies:{}", key.path()));
        }
        assert_eq!(TypeKey::from_path("interactionresponsehandlers"), None);
    }

    #[test]
    fn seven_entries_are_produced_by_six_classes() {
        assert_eq!(ENTRIES.len(), 7);
        let mut classes: Vec<&str> = ENTRIES.iter().map(|entry| entry.handler.class()).collect();
        classes.sort_unstable();
        classes.dedup();
        assert_eq!(classes.len(), 6, "StandardInteraction sert deux clés");
        assert!(!classes.contains(&"SimpleNotificationInteraction"));
        for entry in ENTRIES {
            assert!(entry.source.starts_with("apiimp/initializer/ModInteractionsInitializer.java:"));
        }
        // Six classes déclarent bien la clé sous laquelle elles sont enregistrées — la
        // septième ligne est celle qui ne se répond pas, et le test suivant la nomme.
        for entry in ENTRIES.iter().filter(|entry| entry.key != TypeKey::SimpleNotification) {
            assert_eq!(entry.handler.type_key(), entry.key);
        }
    }

    #[test]
    fn the_notification_class_declares_a_key_that_a_different_class_produces() {
        // La classe dit `simplenotification` (`:66-69`) ...
        assert_eq!(Handler::SimpleNotification.type_key(), TypeKey::SimpleNotification);
        // ... et la clé est fabriquée par `StandardInteraction::new` (`:26-29`).
        let registry = Registry::declared();
        assert_eq!(registry.handler(TypeKey::SimpleNotification), Ok(Handler::Standard));
        assert_eq!(registry.handler(TypeKey::Standard), Ok(Handler::Standard));
    }

    #[test]
    fn a_duplicate_key_is_refused_at_registration() {
        let doubled: &'static [Entry] = &[
            Entry { key: TypeKey::Pos, handler: Handler::PosBased, responses: Responses::Built,
                    source: "test" },
            Entry { key: TypeKey::Pos, handler: Handler::PosBased, responses: Responses::Built,
                    source: "test" },
        ];
        assert_eq!(
            Registry::of(doubled).expect_err("deux fois la même clé"),
            Refusal::DuplicateType { key: TypeKey::Pos }
        );
        assert!(Registry::of(ENTRIES).is_ok(), "la table du mod est saine");
        assert_eq!(Registry::declared().entries().len(), 7);
    }

    #[test]
    fn a_missing_tag_falls_back_to_standard_and_an_unknown_one_is_named() {
        let registry = Registry::declared();
        assert_eq!(registry.create_from(None).map(|entry| entry.key), Ok(TypeKey::Standard));
        assert_eq!(
            registry.create_from(Some("greeting")),
            Err(Refusal::UnknownType { tag: "greeting".to_owned() })
        );
        assert_eq!(
            Refusal::UnknownType { tag: "greeting".to_owned() }.name(),
            "interactions.refusal.unknown_type"
        );
    }

    #[test]
    fn a_tag_with_a_namespace_is_not_a_path_and_neither_is_an_empty_one() {
        let registry = Registry::declared();
        // `new ResourceLocation("minecolonies", "minecolonies:standard")` : `:` est
        // interdit dans un chemin, et le namespace est déjà imposé.
        assert_eq!(
            registry.create_from(Some("minecolonies:standard")),
            Err(Refusal::NotAPath { tag: "minecolonies:standard".to_owned() })
        );
        assert_eq!(
            registry.create_from(Some("")),
            Err(Refusal::NotAPath { tag: String::new() })
        );
        assert_eq!(registry.create_from(Some("quest")).map(|entry| entry.key), Ok(TypeKey::Quest));
    }

    #[test]
    fn the_four_standard_responses_all_lead_nowhere_and_absence_looks_the_same() {
        let registry = Registry::declared();
        let standard = registry.lookup(TypeKey::Standard).expect("enregistrée");
        assert_eq!(standard.possible_responses().to_vec(), STANDARD_RESPONSES.to_vec());
        for label in STANDARD_RESPONSES {
            assert_eq!(standard.next_inquiry(label), None, "{label}");
        }
        // Un libellé absent rend exactement la même chose : `getOrDefault(r, null)` (`:80`).
        assert_eq!(standard.next_inquiry("com.minecolonies.coremod.gui.chat.unknown"), None);
        // Les cinq autres classes remplissent leur map à la construction.
        assert_eq!(Registry::declared().lookup(TypeKey::Pos).expect("enregistrée")
            .possible_responses().len(), 0);
    }
}
