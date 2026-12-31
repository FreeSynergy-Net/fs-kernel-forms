//! The keys of every node of a description file, spelled ONCE: the reader asks for a key, the writer emits it, both by the
//! constant of the node. One module per node; its `ALL` is the full list (the test `keys_tests` walks a written description and refuses
//! a key that is in no list, so a writer cannot invent a key the reader does not know).
//!
//! Pattern: Registry (one description of the fields of each node, shared by reader and writer).

/// The `[[…]]` list keys of the document and the keys of its head (frontend, template and fill share `schema` and `kind`).
pub(crate) mod doc {
    pub const EXTENDS: &str = "extends";
    pub const EXEC: &str = "exec";
    /// The frontend header of `fsf/1`: `format`, `name`, `engine` (they replace `schema`, `kind`, `id`, `exec` of a frontend file).
    pub const FORMAT: &str = "format";
    pub const NAME: &str = "name";
    pub const ENGINE: &str = "engine";
    pub const TITLE: &str = "title";
    pub const STYLE: &str = "style";
    pub const REQUIRES: &str = "requires";
    pub const SOURCE: &str = "source";
    pub const MENU: &str = "menu";
    pub const PAGE: &str = "page";
    pub const ACTION: &str = "action";
    pub const VIEW: &str = "view";
    pub const MESSAGE: &str = "message";
    pub const SAMPLE: &str = "sample";
    pub const FORM_BY_KIND: &str = "form-by-kind";
    #[cfg(test)]
    pub const ALL: &[&str] = &[
        EXTENDS,
        EXEC,
        FORMAT,
        NAME,
        ENGINE,
        TITLE,
        STYLE,
        REQUIRES,
        SOURCE,
        MENU,
        PAGE,
        ACTION,
        VIEW,
        MESSAGE,
        SAMPLE,
        FORM_BY_KIND,
    ];
}

/// Every node that has an id: `elem`.
pub(crate) const ELEM: &str = "elem";

/// `[[requires]]`.
pub(crate) mod requires {
    pub const CONTRACT: &str = "contract";
    #[cfg(test)]
    pub const ALL: &[&str] = &[super::ELEM, CONTRACT];
}

/// `[[source]]`.
pub(crate) mod source {
    pub const N: &str = "n";
    pub const CONTRACT: &str = "contract";
    pub const TYPE: &str = "type";
    pub const SCOPE: &str = "scope";
    #[cfg(test)]
    pub const ALL: &[&str] = &[super::ELEM, N, CONTRACT, TYPE, SCOPE];
}

/// `[[menu]]` and its `[[menu.entries]]`.
pub(crate) mod menu {
    pub const KIND: &str = "kind";
    pub const LABEL: &str = "label";
    pub const SOURCE: &str = "source";
    pub const COMMAND: &str = "command";
    pub const ON: &str = "on";
    pub const KEY: &str = "key";
    pub const VIEW: &str = "view";
    pub const ENTRIES: &str = "entries";
    #[cfg(test)]
    pub const ALL: &[&str] = &[
        super::ELEM,
        KIND,
        LABEL,
        SOURCE,
        COMMAND,
        ON,
        KEY,
        VIEW,
        ENTRIES,
    ];
}

/// `[[page]]`.
pub(crate) mod page {
    pub const PAGE: &str = "page";
    pub const FRAME: &str = "frame";
    pub const NAVIGATION: &str = "navigation";
    pub const PLACE: &str = "place";
    #[cfg(test)]
    pub const ALL: &[&str] = &[super::ELEM, PAGE, FRAME, NAVIGATION, PLACE];
}

/// `[[page.place]]`: a block, a frame (with children in `place`) or a frontend node.
pub(crate) mod place {
    pub const AT: &str = "at";
    pub const NAME: &str = "name";
    pub const BLOCK: &str = "block";
    pub const FRAME: &str = "frame";
    pub const SOURCE: &str = "source";
    pub const TITLE: &str = "title";
    pub const TEXT: &str = "text";
    pub const SET: &str = "set";
    pub const BIND: &str = "bind";
    pub const PLACE: &str = "place";
    pub const FRONTEND: &str = "frontend";
    pub const MODE: &str = "mode";
    pub const SHOWN: &str = "shown";
    pub const SCOPE_FROM: &str = "scope-from";
    pub const USER: &str = "user";
    /// The two keys of the table `frontend = { … }`.
    pub const KEY_EXTENDS: &str = "extends";
    pub const KEY_FRONTEND: &str = "frontend";
    /// The one key of a setting value `{ setting = "…" }`.
    pub const SETTING: &str = "setting";
    #[cfg(test)]
    pub const ALL: &[&str] = &[
        super::ELEM,
        AT,
        NAME,
        BLOCK,
        FRAME,
        SOURCE,
        TITLE,
        TEXT,
        SET,
        BIND,
        PLACE,
        FRONTEND,
        MODE,
        SHOWN,
        SCOPE_FROM,
        USER,
    ];
}

/// `[[page.place.bind]]`.
pub(crate) mod bind {
    pub const SLOT: &str = "slot";
    pub const NTH: &str = "nth";
    pub const FIELD: &str = "field";
    pub const ROLE: &str = "role";
    pub const GROUPING: &str = "grouping";
    pub const ORDER: &str = "order";
    pub const COMMAND: &str = "command";
    pub const LOCK: &str = "lock";
    pub const CONDITION: &str = "condition";
    pub const SOURCE: &str = "source";
    pub const SCHEMES: &str = "schemes";
    pub const SCHEME: &str = "scheme";
    #[cfg(test)]
    pub const ALL: &[&str] = &[
        super::ELEM,
        SLOT,
        NTH,
        FIELD,
        ROLE,
        GROUPING,
        ORDER,
        COMMAND,
        LOCK,
        CONDITION,
        SOURCE,
        SCHEMES,
    ];
}

/// `[[action]]` (also the `with` table of an `insert` op).
pub(crate) mod action {
    pub const TRIGGER: &str = "trigger";
    pub const AT: &str = "at";
    pub const SOURCE: &str = "source";
    pub const COMMAND: &str = "command";
    pub const WORKFLOW: &str = "workflow";
    pub const OPEN: &str = "open";
    pub const CONFIRM: &str = "confirm";
    #[cfg(test)]
    pub const ALL: &[&str] = &[
        super::ELEM,
        TRIGGER,
        AT,
        SOURCE,
        COMMAND,
        WORKFLOW,
        OPEN,
        CONFIRM,
    ];
}

/// `[[view]]` and its `[[view.order]]`.
pub(crate) mod view {
    pub const VIEW: &str = "view";
    pub const OWNER: &str = "owner";
    pub const BLOCK: &str = "block";
    pub const GROUPING: &str = "grouping";
    pub const SEARCH: &str = "search";
    pub const ORDER: &str = "order";
    #[cfg(test)]
    pub const ALL: &[&str] = &[super::ELEM, VIEW, OWNER, BLOCK, GROUPING, SEARCH, ORDER];
    pub mod order {
        pub const BY: &str = "by";
        pub const NAME: &str = "name";
        pub const DESCENDING: &str = "descending";
        #[cfg(test)]
        pub const ALL: &[&str] = &[super::super::ELEM, BY, NAME, DESCENDING];
    }
}

/// `[[message]]`.
pub(crate) mod message {
    pub const KEY: &str = "key";
    pub const LANG: &str = "lang";
    pub const TEXT: &str = "text";
    #[cfg(test)]
    pub const ALL: &[&str] = &[super::ELEM, KEY, LANG, TEXT];
}
