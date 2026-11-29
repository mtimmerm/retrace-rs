//! Icons: [Bulma's icon](https://bulma.io/documentation/elements/icon/)s, drawn with Font Awesome Free's icon font.
//!
//! Generated from the widget mapping `icon.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `icon` style, separated from the others by `-`.
pub const ICON_NAMES: [&str; 115] = [
    "house",
    "bars",
    "ellipsis",
    "ellipsis-vertical",
    "xmark",
    "check",
    "plus",
    "minus",
    "magnifying-glass",
    "gear",
    "sliders",
    "filter",
    "arrow-left",
    "arrow-right",
    "arrow-up",
    "arrow-down",
    "chevron-left",
    "chevron-right",
    "chevron-up",
    "chevron-down",
    "arrow-rotate-left",
    "arrow-rotate-right",
    "arrow-up-right-from-square",
    "expand",
    "compress",
    "bell",
    "bell-slash",
    "circle-info",
    "circle-question",
    "circle-exclamation",
    "triangle-exclamation",
    "circle-check",
    "circle-xmark",
    "lock",
    "lock-open",
    "eye",
    "eye-slash",
    "star",
    "thumbs-up",
    "bookmark",
    "thumbtack",
    "link",
    "paperclip",
    "share-nodes",
    "download",
    "upload",
    "cloud",
    "trash",
    "pen",
    "pen-to-square",
    "copy",
    "paste",
    "scissors",
    "floppy-disk",
    "file",
    "file-lines",
    "file-code",
    "folder",
    "folder-open",
    "image",
    "calendar",
    "calendar-days",
    "clock",
    "user",
    "users",
    "circle-user",
    "right-from-bracket",
    "right-to-bracket",
    "envelope",
    "inbox",
    "paper-plane",
    "comment",
    "comments",
    "message",
    "at",
    "phone",
    "video",
    "microphone",
    "microphone-slash",
    "face-smile",
    "reply",
    "reply-all",
    "share",
    "hashtag",
    "bold",
    "italic",
    "underline",
    "strikethrough",
    "heading",
    "list",
    "list-ul",
    "list-ol",
    "list-check",
    "align-left",
    "align-center",
    "align-right",
    "align-justify",
    "indent",
    "outdent",
    "quote-left",
    "code",
    "table",
    "terminal",
    "code-branch",
    "code-merge",
    "code-commit",
    "code-pull-request",
    "bug",
    "play",
    "pause",
    "stop",
    "database",
    "wrench",
    "github",
    "git-alt",
];

/// The `icon` style `house`.
pub const ICON_STYLE_HOUSE: &str = "house";

/// The `icon` style `bars`.
pub const ICON_STYLE_BARS: &str = "bars";

/// The `icon` style `ellipsis`.
pub const ICON_STYLE_ELLIPSIS: &str = "ellipsis";

/// The `icon` style `ellipsis-vertical`.
pub const ICON_STYLE_ELLIPSIS_VERTICAL: &str = "ellipsis-vertical";

/// The `icon` style `xmark`.
pub const ICON_STYLE_XMARK: &str = "xmark";

/// The `icon` style `check`.
pub const ICON_STYLE_CHECK: &str = "check";

/// The `icon` style `plus`.
pub const ICON_STYLE_PLUS: &str = "plus";

/// The `icon` style `minus`.
pub const ICON_STYLE_MINUS: &str = "minus";

/// The `icon` style `magnifying-glass`.
pub const ICON_STYLE_MAGNIFYING_GLASS: &str = "magnifying-glass";

/// The `icon` style `gear`.
pub const ICON_STYLE_GEAR: &str = "gear";

/// The `icon` style `sliders`.
pub const ICON_STYLE_SLIDERS: &str = "sliders";

/// The `icon` style `filter`.
pub const ICON_STYLE_FILTER: &str = "filter";

/// The `icon` style `arrow-left`.
pub const ICON_STYLE_ARROW_LEFT: &str = "arrow-left";

/// The `icon` style `arrow-right`.
pub const ICON_STYLE_ARROW_RIGHT: &str = "arrow-right";

/// The `icon` style `arrow-up`.
pub const ICON_STYLE_ARROW_UP: &str = "arrow-up";

/// The `icon` style `arrow-down`.
pub const ICON_STYLE_ARROW_DOWN: &str = "arrow-down";

/// The `icon` style `chevron-left`.
pub const ICON_STYLE_CHEVRON_LEFT: &str = "chevron-left";

/// The `icon` style `chevron-right`.
pub const ICON_STYLE_CHEVRON_RIGHT: &str = "chevron-right";

/// The `icon` style `chevron-up`.
pub const ICON_STYLE_CHEVRON_UP: &str = "chevron-up";

/// The `icon` style `chevron-down`.
pub const ICON_STYLE_CHEVRON_DOWN: &str = "chevron-down";

/// The `icon` style `arrow-rotate-left`.
pub const ICON_STYLE_ARROW_ROTATE_LEFT: &str = "arrow-rotate-left";

/// The `icon` style `arrow-rotate-right`.
pub const ICON_STYLE_ARROW_ROTATE_RIGHT: &str = "arrow-rotate-right";

/// The `icon` style `arrow-up-right-from-square`.
pub const ICON_STYLE_ARROW_UP_RIGHT_FROM_SQUARE: &str = "arrow-up-right-from-square";

/// The `icon` style `expand`.
pub const ICON_STYLE_EXPAND: &str = "expand";

/// The `icon` style `compress`.
pub const ICON_STYLE_COMPRESS: &str = "compress";

/// The `icon` style `bell`.
pub const ICON_STYLE_BELL: &str = "bell";

/// The `icon` style `bell-slash`.
pub const ICON_STYLE_BELL_SLASH: &str = "bell-slash";

/// The `icon` style `circle-info`.
pub const ICON_STYLE_CIRCLE_INFO: &str = "circle-info";

/// The `icon` style `circle-question`.
pub const ICON_STYLE_CIRCLE_QUESTION: &str = "circle-question";

/// The `icon` style `circle-exclamation`.
pub const ICON_STYLE_CIRCLE_EXCLAMATION: &str = "circle-exclamation";

/// The `icon` style `triangle-exclamation`.
pub const ICON_STYLE_TRIANGLE_EXCLAMATION: &str = "triangle-exclamation";

/// The `icon` style `circle-check`.
pub const ICON_STYLE_CIRCLE_CHECK: &str = "circle-check";

/// The `icon` style `circle-xmark`.
pub const ICON_STYLE_CIRCLE_XMARK: &str = "circle-xmark";

/// The `icon` style `lock`.
pub const ICON_STYLE_LOCK: &str = "lock";

/// The `icon` style `lock-open`.
pub const ICON_STYLE_LOCK_OPEN: &str = "lock-open";

/// The `icon` style `eye`.
pub const ICON_STYLE_EYE: &str = "eye";

/// The `icon` style `eye-slash`.
pub const ICON_STYLE_EYE_SLASH: &str = "eye-slash";

/// The `icon` style `star`.
pub const ICON_STYLE_STAR: &str = "star";

/// The `icon` style `thumbs-up`.
pub const ICON_STYLE_THUMBS_UP: &str = "thumbs-up";

/// The `icon` style `bookmark`.
pub const ICON_STYLE_BOOKMARK: &str = "bookmark";

/// The `icon` style `thumbtack`.
pub const ICON_STYLE_THUMBTACK: &str = "thumbtack";

/// The `icon` style `link`.
pub const ICON_STYLE_LINK: &str = "link";

/// The `icon` style `paperclip`.
pub const ICON_STYLE_PAPERCLIP: &str = "paperclip";

/// The `icon` style `share-nodes`.
pub const ICON_STYLE_SHARE_NODES: &str = "share-nodes";

/// The `icon` style `download`.
pub const ICON_STYLE_DOWNLOAD: &str = "download";

/// The `icon` style `upload`.
pub const ICON_STYLE_UPLOAD: &str = "upload";

/// The `icon` style `cloud`.
pub const ICON_STYLE_CLOUD: &str = "cloud";

/// The `icon` style `trash`.
pub const ICON_STYLE_TRASH: &str = "trash";

/// The `icon` style `pen`.
pub const ICON_STYLE_PEN: &str = "pen";

/// The `icon` style `pen-to-square`.
pub const ICON_STYLE_PEN_TO_SQUARE: &str = "pen-to-square";

/// The `icon` style `copy`.
pub const ICON_STYLE_COPY: &str = "copy";

/// The `icon` style `paste`.
pub const ICON_STYLE_PASTE: &str = "paste";

/// The `icon` style `scissors`.
pub const ICON_STYLE_SCISSORS: &str = "scissors";

/// The `icon` style `floppy-disk`.
pub const ICON_STYLE_FLOPPY_DISK: &str = "floppy-disk";

/// The `icon` style `file`.
pub const ICON_STYLE_FILE: &str = "file";

/// The `icon` style `file-lines`.
pub const ICON_STYLE_FILE_LINES: &str = "file-lines";

/// The `icon` style `file-code`.
pub const ICON_STYLE_FILE_CODE: &str = "file-code";

/// The `icon` style `folder`.
pub const ICON_STYLE_FOLDER: &str = "folder";

/// The `icon` style `folder-open`.
pub const ICON_STYLE_FOLDER_OPEN: &str = "folder-open";

/// The `icon` style `image`.
pub const ICON_STYLE_IMAGE: &str = "image";

/// The `icon` style `calendar`.
pub const ICON_STYLE_CALENDAR: &str = "calendar";

/// The `icon` style `calendar-days`.
pub const ICON_STYLE_CALENDAR_DAYS: &str = "calendar-days";

/// The `icon` style `clock`.
pub const ICON_STYLE_CLOCK: &str = "clock";

/// The `icon` style `user`.
pub const ICON_STYLE_USER: &str = "user";

/// The `icon` style `users`.
pub const ICON_STYLE_USERS: &str = "users";

/// The `icon` style `circle-user`.
pub const ICON_STYLE_CIRCLE_USER: &str = "circle-user";

/// The `icon` style `right-from-bracket`.
pub const ICON_STYLE_RIGHT_FROM_BRACKET: &str = "right-from-bracket";

/// The `icon` style `right-to-bracket`.
pub const ICON_STYLE_RIGHT_TO_BRACKET: &str = "right-to-bracket";

/// The `icon` style `envelope`.
pub const ICON_STYLE_ENVELOPE: &str = "envelope";

/// The `icon` style `inbox`.
pub const ICON_STYLE_INBOX: &str = "inbox";

/// The `icon` style `paper-plane`.
pub const ICON_STYLE_PAPER_PLANE: &str = "paper-plane";

/// The `icon` style `comment`.
pub const ICON_STYLE_COMMENT: &str = "comment";

/// The `icon` style `comments`.
pub const ICON_STYLE_COMMENTS: &str = "comments";

/// The `icon` style `message`.
pub const ICON_STYLE_MESSAGE: &str = "message";

/// The `icon` style `at`.
pub const ICON_STYLE_AT: &str = "at";

/// The `icon` style `phone`.
pub const ICON_STYLE_PHONE: &str = "phone";

/// The `icon` style `video`.
pub const ICON_STYLE_VIDEO: &str = "video";

/// The `icon` style `microphone`.
pub const ICON_STYLE_MICROPHONE: &str = "microphone";

/// The `icon` style `microphone-slash`.
pub const ICON_STYLE_MICROPHONE_SLASH: &str = "microphone-slash";

/// The `icon` style `face-smile`.
pub const ICON_STYLE_FACE_SMILE: &str = "face-smile";

/// The `icon` style `reply`.
pub const ICON_STYLE_REPLY: &str = "reply";

/// The `icon` style `reply-all`.
pub const ICON_STYLE_REPLY_ALL: &str = "reply-all";

/// The `icon` style `share`.
pub const ICON_STYLE_SHARE: &str = "share";

/// The `icon` style `hashtag`.
pub const ICON_STYLE_HASHTAG: &str = "hashtag";

/// The `icon` style `bold`.
pub const ICON_STYLE_BOLD: &str = "bold";

/// The `icon` style `italic`.
pub const ICON_STYLE_ITALIC: &str = "italic";

/// The `icon` style `underline`.
pub const ICON_STYLE_UNDERLINE: &str = "underline";

/// The `icon` style `strikethrough`.
pub const ICON_STYLE_STRIKETHROUGH: &str = "strikethrough";

/// The `icon` style `heading`.
pub const ICON_STYLE_HEADING: &str = "heading";

/// The `icon` style `list`.
pub const ICON_STYLE_LIST: &str = "list";

/// The `icon` style `list-ul`.
pub const ICON_STYLE_LIST_UL: &str = "list-ul";

/// The `icon` style `list-ol`.
pub const ICON_STYLE_LIST_OL: &str = "list-ol";

/// The `icon` style `list-check`.
pub const ICON_STYLE_LIST_CHECK: &str = "list-check";

/// The `icon` style `align-left`.
pub const ICON_STYLE_ALIGN_LEFT: &str = "align-left";

/// The `icon` style `align-center`.
pub const ICON_STYLE_ALIGN_CENTER: &str = "align-center";

/// The `icon` style `align-right`.
pub const ICON_STYLE_ALIGN_RIGHT: &str = "align-right";

/// The `icon` style `align-justify`.
pub const ICON_STYLE_ALIGN_JUSTIFY: &str = "align-justify";

/// The `icon` style `indent`.
pub const ICON_STYLE_INDENT: &str = "indent";

/// The `icon` style `outdent`.
pub const ICON_STYLE_OUTDENT: &str = "outdent";

/// The `icon` style `quote-left`.
pub const ICON_STYLE_QUOTE_LEFT: &str = "quote-left";

/// The `icon` style `code`.
pub const ICON_STYLE_CODE: &str = "code";

/// The `icon` style `table`.
pub const ICON_STYLE_TABLE: &str = "table";

/// The `icon` style `terminal`.
pub const ICON_STYLE_TERMINAL: &str = "terminal";

/// The `icon` style `code-branch`.
pub const ICON_STYLE_CODE_BRANCH: &str = "code-branch";

/// The `icon` style `code-merge`.
pub const ICON_STYLE_CODE_MERGE: &str = "code-merge";

/// The `icon` style `code-commit`.
pub const ICON_STYLE_CODE_COMMIT: &str = "code-commit";

/// The `icon` style `code-pull-request`.
pub const ICON_STYLE_CODE_PULL_REQUEST: &str = "code-pull-request";

/// The `icon` style `bug`.
pub const ICON_STYLE_BUG: &str = "bug";

/// The `icon` style `play`.
pub const ICON_STYLE_PLAY: &str = "play";

/// The `icon` style `pause`.
pub const ICON_STYLE_PAUSE: &str = "pause";

/// The `icon` style `stop`.
pub const ICON_STYLE_STOP: &str = "stop";

/// The `icon` style `database`.
pub const ICON_STYLE_DATABASE: &str = "database";

/// The `icon` style `wrench`.
pub const ICON_STYLE_WRENCH: &str = "wrench";

/// The `icon` style `github`.
pub const ICON_STYLE_GITHUB: &str = "github";

/// The `icon` style `git-alt`.
pub const ICON_STYLE_GIT_ALT: &str = "git-alt";

/// Every style that the widget is registered for.
pub const ICON_STYLES: [&str; 115] = [
    ICON_STYLE_HOUSE,
    ICON_STYLE_BARS,
    ICON_STYLE_ELLIPSIS,
    ICON_STYLE_ELLIPSIS_VERTICAL,
    ICON_STYLE_XMARK,
    ICON_STYLE_CHECK,
    ICON_STYLE_PLUS,
    ICON_STYLE_MINUS,
    ICON_STYLE_MAGNIFYING_GLASS,
    ICON_STYLE_GEAR,
    ICON_STYLE_SLIDERS,
    ICON_STYLE_FILTER,
    ICON_STYLE_ARROW_LEFT,
    ICON_STYLE_ARROW_RIGHT,
    ICON_STYLE_ARROW_UP,
    ICON_STYLE_ARROW_DOWN,
    ICON_STYLE_CHEVRON_LEFT,
    ICON_STYLE_CHEVRON_RIGHT,
    ICON_STYLE_CHEVRON_UP,
    ICON_STYLE_CHEVRON_DOWN,
    ICON_STYLE_ARROW_ROTATE_LEFT,
    ICON_STYLE_ARROW_ROTATE_RIGHT,
    ICON_STYLE_ARROW_UP_RIGHT_FROM_SQUARE,
    ICON_STYLE_EXPAND,
    ICON_STYLE_COMPRESS,
    ICON_STYLE_BELL,
    ICON_STYLE_BELL_SLASH,
    ICON_STYLE_CIRCLE_INFO,
    ICON_STYLE_CIRCLE_QUESTION,
    ICON_STYLE_CIRCLE_EXCLAMATION,
    ICON_STYLE_TRIANGLE_EXCLAMATION,
    ICON_STYLE_CIRCLE_CHECK,
    ICON_STYLE_CIRCLE_XMARK,
    ICON_STYLE_LOCK,
    ICON_STYLE_LOCK_OPEN,
    ICON_STYLE_EYE,
    ICON_STYLE_EYE_SLASH,
    ICON_STYLE_STAR,
    ICON_STYLE_THUMBS_UP,
    ICON_STYLE_BOOKMARK,
    ICON_STYLE_THUMBTACK,
    ICON_STYLE_LINK,
    ICON_STYLE_PAPERCLIP,
    ICON_STYLE_SHARE_NODES,
    ICON_STYLE_DOWNLOAD,
    ICON_STYLE_UPLOAD,
    ICON_STYLE_CLOUD,
    ICON_STYLE_TRASH,
    ICON_STYLE_PEN,
    ICON_STYLE_PEN_TO_SQUARE,
    ICON_STYLE_COPY,
    ICON_STYLE_PASTE,
    ICON_STYLE_SCISSORS,
    ICON_STYLE_FLOPPY_DISK,
    ICON_STYLE_FILE,
    ICON_STYLE_FILE_LINES,
    ICON_STYLE_FILE_CODE,
    ICON_STYLE_FOLDER,
    ICON_STYLE_FOLDER_OPEN,
    ICON_STYLE_IMAGE,
    ICON_STYLE_CALENDAR,
    ICON_STYLE_CALENDAR_DAYS,
    ICON_STYLE_CLOCK,
    ICON_STYLE_USER,
    ICON_STYLE_USERS,
    ICON_STYLE_CIRCLE_USER,
    ICON_STYLE_RIGHT_FROM_BRACKET,
    ICON_STYLE_RIGHT_TO_BRACKET,
    ICON_STYLE_ENVELOPE,
    ICON_STYLE_INBOX,
    ICON_STYLE_PAPER_PLANE,
    ICON_STYLE_COMMENT,
    ICON_STYLE_COMMENTS,
    ICON_STYLE_MESSAGE,
    ICON_STYLE_AT,
    ICON_STYLE_PHONE,
    ICON_STYLE_VIDEO,
    ICON_STYLE_MICROPHONE,
    ICON_STYLE_MICROPHONE_SLASH,
    ICON_STYLE_FACE_SMILE,
    ICON_STYLE_REPLY,
    ICON_STYLE_REPLY_ALL,
    ICON_STYLE_SHARE,
    ICON_STYLE_HASHTAG,
    ICON_STYLE_BOLD,
    ICON_STYLE_ITALIC,
    ICON_STYLE_UNDERLINE,
    ICON_STYLE_STRIKETHROUGH,
    ICON_STYLE_HEADING,
    ICON_STYLE_LIST,
    ICON_STYLE_LIST_UL,
    ICON_STYLE_LIST_OL,
    ICON_STYLE_LIST_CHECK,
    ICON_STYLE_ALIGN_LEFT,
    ICON_STYLE_ALIGN_CENTER,
    ICON_STYLE_ALIGN_RIGHT,
    ICON_STYLE_ALIGN_JUSTIFY,
    ICON_STYLE_INDENT,
    ICON_STYLE_OUTDENT,
    ICON_STYLE_QUOTE_LEFT,
    ICON_STYLE_CODE,
    ICON_STYLE_TABLE,
    ICON_STYLE_TERMINAL,
    ICON_STYLE_CODE_BRANCH,
    ICON_STYLE_CODE_MERGE,
    ICON_STYLE_CODE_COMMIT,
    ICON_STYLE_CODE_PULL_REQUEST,
    ICON_STYLE_BUG,
    ICON_STYLE_PLAY,
    ICON_STYLE_PAUSE,
    ICON_STYLE_STOP,
    ICON_STYLE_DATABASE,
    ICON_STYLE_WRENCH,
    ICON_STYLE_GITHUB,
    ICON_STYLE_GIT_ALT,
];

/// The property for the text that assistive technologies read as what an icon
/// shows.  An icon without one is hidden from them, as decoration.
pub const ICON_PROP_LABEL: &str = "label";

/// The property for an icon's size: `small`, `normal` (the default), `medium`, or
/// `large`.
pub const ICON_PROP_SIZE: &str = "size";

/// The property for an icon's animation: one of Font Awesome's, `spin`,
/// `spin-pulse`, `beat`, `fade`, `beat-fade`, `bounce`, `flip`, or `shake`.
pub const ICON_PROP_ANIMATION: &str = "animation";

/// The property for how far an icon is turned, clockwise: `90`, `180`, or `270`.
pub const ICON_PROP_ROTATE: &str = "rotate";

/// The property for how an icon is mirrored: `horizontal`, `vertical`, or `both`.
pub const ICON_PROP_FLIP: &str = "flip";

/// Renders an icon as Bulma's `icon`, a box of the icon's size, with Font Awesome Free's
/// icon of the element's style's name in it, drawn with its icon font, as in `house`
/// ([`ICON_STYLE_HOUSE`]): see [`ICON_NAMES`].  The design system installs the font, in
/// each of Font Awesome Free's families, `solid`, `regular`, and `brands`.
///
/// The icon is hidden from assistive technologies, as decoration, unless its
/// [`label`](ICON_PROP_LABEL) is set, which they read as what it shows.  The
/// [`ICON_PROP_SIZE`], [`ICON_PROP_ANIMATION`], [`ICON_PROP_ROTATE`], and
/// [`ICON_PROP_FLIP`] properties are Bulma's and Font Awesome's classes for them, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the icon's box's.
pub fn render_icon(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let names = match style {
        "house" => "fa-solid fa-house",
        "bars" => "fa-solid fa-bars",
        "ellipsis" => "fa-solid fa-ellipsis",
        "ellipsis-vertical" => "fa-solid fa-ellipsis-vertical",
        "xmark" => "fa-solid fa-xmark",
        "check" => "fa-solid fa-check",
        "plus" => "fa-solid fa-plus",
        "minus" => "fa-solid fa-minus",
        "magnifying-glass" => "fa-solid fa-magnifying-glass",
        "gear" => "fa-solid fa-gear",
        "sliders" => "fa-solid fa-sliders",
        "filter" => "fa-solid fa-filter",
        "arrow-left" => "fa-solid fa-arrow-left",
        "arrow-right" => "fa-solid fa-arrow-right",
        "arrow-up" => "fa-solid fa-arrow-up",
        "arrow-down" => "fa-solid fa-arrow-down",
        "chevron-left" => "fa-solid fa-chevron-left",
        "chevron-right" => "fa-solid fa-chevron-right",
        "chevron-up" => "fa-solid fa-chevron-up",
        "chevron-down" => "fa-solid fa-chevron-down",
        "arrow-rotate-left" => "fa-solid fa-arrow-rotate-left",
        "arrow-rotate-right" => "fa-solid fa-arrow-rotate-right",
        "arrow-up-right-from-square" => "fa-solid fa-arrow-up-right-from-square",
        "expand" => "fa-solid fa-expand",
        "compress" => "fa-solid fa-compress",
        "bell" => "fa-solid fa-bell",
        "bell-slash" => "fa-solid fa-bell-slash",
        "circle-info" => "fa-solid fa-circle-info",
        "circle-question" => "fa-solid fa-circle-question",
        "circle-exclamation" => "fa-solid fa-circle-exclamation",
        "triangle-exclamation" => "fa-solid fa-triangle-exclamation",
        "circle-check" => "fa-solid fa-circle-check",
        "circle-xmark" => "fa-solid fa-circle-xmark",
        "lock" => "fa-solid fa-lock",
        "lock-open" => "fa-solid fa-lock-open",
        "eye" => "fa-solid fa-eye",
        "eye-slash" => "fa-solid fa-eye-slash",
        "star" => "fa-solid fa-star",
        "thumbs-up" => "fa-solid fa-thumbs-up",
        "bookmark" => "fa-solid fa-bookmark",
        "thumbtack" => "fa-solid fa-thumbtack",
        "link" => "fa-solid fa-link",
        "paperclip" => "fa-solid fa-paperclip",
        "share-nodes" => "fa-solid fa-share-nodes",
        "download" => "fa-solid fa-download",
        "upload" => "fa-solid fa-upload",
        "cloud" => "fa-solid fa-cloud",
        "trash" => "fa-solid fa-trash",
        "pen" => "fa-solid fa-pen",
        "pen-to-square" => "fa-solid fa-pen-to-square",
        "copy" => "fa-solid fa-copy",
        "paste" => "fa-solid fa-paste",
        "scissors" => "fa-solid fa-scissors",
        "floppy-disk" => "fa-solid fa-floppy-disk",
        "file" => "fa-solid fa-file",
        "file-lines" => "fa-solid fa-file-lines",
        "file-code" => "fa-solid fa-file-code",
        "folder" => "fa-solid fa-folder",
        "folder-open" => "fa-solid fa-folder-open",
        "image" => "fa-solid fa-image",
        "calendar" => "fa-solid fa-calendar",
        "calendar-days" => "fa-solid fa-calendar-days",
        "clock" => "fa-solid fa-clock",
        "user" => "fa-solid fa-user",
        "users" => "fa-solid fa-users",
        "circle-user" => "fa-solid fa-circle-user",
        "right-from-bracket" => "fa-solid fa-right-from-bracket",
        "right-to-bracket" => "fa-solid fa-right-to-bracket",
        "envelope" => "fa-solid fa-envelope",
        "inbox" => "fa-solid fa-inbox",
        "paper-plane" => "fa-solid fa-paper-plane",
        "comment" => "fa-solid fa-comment",
        "comments" => "fa-solid fa-comments",
        "message" => "fa-solid fa-message",
        "at" => "fa-solid fa-at",
        "phone" => "fa-solid fa-phone",
        "video" => "fa-solid fa-video",
        "microphone" => "fa-solid fa-microphone",
        "microphone-slash" => "fa-solid fa-microphone-slash",
        "face-smile" => "fa-solid fa-face-smile",
        "reply" => "fa-solid fa-reply",
        "reply-all" => "fa-solid fa-reply-all",
        "share" => "fa-solid fa-share",
        "hashtag" => "fa-solid fa-hashtag",
        "bold" => "fa-solid fa-bold",
        "italic" => "fa-solid fa-italic",
        "underline" => "fa-solid fa-underline",
        "strikethrough" => "fa-solid fa-strikethrough",
        "heading" => "fa-solid fa-heading",
        "list" => "fa-solid fa-list",
        "list-ul" => "fa-solid fa-list-ul",
        "list-ol" => "fa-solid fa-list-ol",
        "list-check" => "fa-solid fa-list-check",
        "align-left" => "fa-solid fa-align-left",
        "align-center" => "fa-solid fa-align-center",
        "align-right" => "fa-solid fa-align-right",
        "align-justify" => "fa-solid fa-align-justify",
        "indent" => "fa-solid fa-indent",
        "outdent" => "fa-solid fa-outdent",
        "quote-left" => "fa-solid fa-quote-left",
        "code" => "fa-solid fa-code",
        "table" => "fa-solid fa-table",
        "terminal" => "fa-solid fa-terminal",
        "code-branch" => "fa-solid fa-code-branch",
        "code-merge" => "fa-solid fa-code-merge",
        "code-commit" => "fa-solid fa-code-commit",
        "code-pull-request" => "fa-solid fa-code-pull-request",
        "bug" => "fa-solid fa-bug",
        "play" => "fa-solid fa-play",
        "pause" => "fa-solid fa-pause",
        "stop" => "fa-solid fa-stop",
        "database" => "fa-solid fa-database",
        "wrench" => "fa-solid fa-wrench",
        "github" => "fa-brands fa-github",
        "git-alt" => "fa-brands fa-git-alt",
        _ => "",
    };
    rsx! {
        span {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("icon"), match retrace_dioxus::text_of(&element.prop(ICON_PROP_SIZE)).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            "role": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(ICON_PROP_LABEL)) { retrace_core::PropValue::from("img") } else { retrace_core::PropValue::Null }),
            "aria-label": retrace_dioxus::attribute(element.prop(ICON_PROP_LABEL)),
            "aria-hidden": retrace_dioxus::attribute(if !retrace_dioxus::truthy(&element.prop(ICON_PROP_LABEL)) { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
            i {
                "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from(names), match retrace_dioxus::text_of(&element.prop(ICON_PROP_SIZE)).as_deref() { Some("medium") => retrace_core::PropValue::from("fa-lg"), Some("large") => retrace_core::PropValue::from("fa-2x"), _ => retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(ICON_PROP_ANIMATION)) { retrace_dioxus::concat(&[retrace_core::PropValue::from("fa-"), element.prop(ICON_PROP_ANIMATION)]) } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(ICON_PROP_ROTATE)) { retrace_dioxus::concat(&[retrace_core::PropValue::from("fa-rotate-"), element.prop(ICON_PROP_ROTATE)]) } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(ICON_PROP_FLIP)) { retrace_dioxus::concat(&[retrace_core::PropValue::from("fa-flip-"), element.prop(ICON_PROP_FLIP)]) } else { retrace_core::PropValue::Null }])),
            }
        }
    }
}

/// Register the widget for each style in [`ICON_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/icon.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/icon.scss");
    for style in ICON_STYLES {
        registration.register(retrace_core::IFACE_ICON, style, Arc::new(render_icon));
    }
}
