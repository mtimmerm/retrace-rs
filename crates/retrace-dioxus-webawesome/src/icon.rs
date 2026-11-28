//! Icons: [`<wa-icon>`](https://webawesome.com/docs/components/icon), each drawn from an
//! SVG file that comes with the app: the crate's [vendored icons](VENDORED_ICONS), and
//! any the app [registers](crate::register_icon).
//!
//! See the crate documentation for an overview.

use std::sync::Arc;

use dioxus::prelude::*;
use retrace_dioxus::ElementRef;

use retrace_dioxus::{flag_attribute, text_attribute};

/// The version of Font Awesome Free that the vendored icons come from: the version that
/// Web Awesome uses.
pub const FONTAWESOME_VERSION: &str = "7.3.0";

/// The vendored icons' SVG files, vendored in the crate by the `update_webawesome`
/// example, as a folder asset: each icon's file is its name with `.svg`.
const ICONS: Asset = asset!("/vendor/icons", AssetOptions::folder());

/// The URL of the folder that the vendored icons are served from: each icon's file is
/// its name with `.svg`, in this folder.  When the app is run with `cargo run`, it is
/// the path of the folder in the crate's directory.
pub fn icons_base_url() -> String {
    ICONS.to_string()
}

/// The URL of the vendored icon `name`'s SVG file.
pub(crate) fn vendored_icon_url(name: &str) -> String {
    format!("{ICONS}/{name}.svg")
}

/// Defines a constant for each vendored icon, and [`VENDORED_ICONS`], all of them.
macro_rules! vendored_icons {
    ($($constant:ident = $folder:literal $name:literal,)*) => {
        $(
            #[doc = concat!(
                "The icon `", $name, "`, from Font Awesome Free's `", $folder, "` icons."
            )]
            pub const $constant: &str = $name;
        )*

        /// The icons that come with the crate, which
        /// [`register_widgets`](crate::register_widgets) registers: each one's name, which
        /// is its element's style, and the folder of Font Awesome Free's SVG files that
        /// it comes from (`solid` or `brands`).  They are the icons most likely to be
        /// needed in a messaging app, a document editor, or an IDE.  An app registers any
        /// other icons it uses itself, with [`register_icon`](crate::register_icon).
        pub const VENDORED_ICONS: &[(&str, &str)] = &[$(($name, $folder)),*];
    };
}

vendored_icons! {
    // The app's frame, and navigation.
    ICON_HOUSE = "solid" "house",
    ICON_BARS = "solid" "bars",
    ICON_ELLIPSIS = "solid" "ellipsis",
    ICON_ELLIPSIS_VERTICAL = "solid" "ellipsis-vertical",
    ICON_XMARK = "solid" "xmark",
    ICON_CHECK = "solid" "check",
    ICON_PLUS = "solid" "plus",
    ICON_MINUS = "solid" "minus",
    ICON_MAGNIFYING_GLASS = "solid" "magnifying-glass",
    ICON_GEAR = "solid" "gear",
    ICON_SLIDERS = "solid" "sliders",
    ICON_FILTER = "solid" "filter",
    ICON_ARROW_LEFT = "solid" "arrow-left",
    ICON_ARROW_RIGHT = "solid" "arrow-right",
    ICON_ARROW_UP = "solid" "arrow-up",
    ICON_ARROW_DOWN = "solid" "arrow-down",
    ICON_CHEVRON_LEFT = "solid" "chevron-left",
    ICON_CHEVRON_RIGHT = "solid" "chevron-right",
    ICON_CHEVRON_UP = "solid" "chevron-up",
    ICON_CHEVRON_DOWN = "solid" "chevron-down",
    ICON_ARROW_ROTATE_LEFT = "solid" "arrow-rotate-left",
    ICON_ARROW_ROTATE_RIGHT = "solid" "arrow-rotate-right",
    ICON_ARROW_UP_RIGHT_FROM_SQUARE = "solid" "arrow-up-right-from-square",
    ICON_EXPAND = "solid" "expand",
    ICON_COMPRESS = "solid" "compress",
    // Status and feedback.
    ICON_BELL = "solid" "bell",
    ICON_BELL_SLASH = "solid" "bell-slash",
    ICON_CIRCLE_INFO = "solid" "circle-info",
    ICON_CIRCLE_QUESTION = "solid" "circle-question",
    ICON_CIRCLE_EXCLAMATION = "solid" "circle-exclamation",
    ICON_TRIANGLE_EXCLAMATION = "solid" "triangle-exclamation",
    ICON_CIRCLE_CHECK = "solid" "circle-check",
    ICON_CIRCLE_XMARK = "solid" "circle-xmark",
    ICON_LOCK = "solid" "lock",
    ICON_LOCK_OPEN = "solid" "lock-open",
    ICON_EYE = "solid" "eye",
    ICON_EYE_SLASH = "solid" "eye-slash",
    ICON_STAR = "solid" "star",
    ICON_THUMBS_UP = "solid" "thumbs-up",
    ICON_BOOKMARK = "solid" "bookmark",
    ICON_THUMBTACK = "solid" "thumbtack",
    // Files and editing.
    ICON_LINK = "solid" "link",
    ICON_PAPERCLIP = "solid" "paperclip",
    ICON_SHARE_NODES = "solid" "share-nodes",
    ICON_DOWNLOAD = "solid" "download",
    ICON_UPLOAD = "solid" "upload",
    ICON_CLOUD = "solid" "cloud",
    ICON_TRASH = "solid" "trash",
    ICON_PEN = "solid" "pen",
    ICON_PEN_TO_SQUARE = "solid" "pen-to-square",
    ICON_COPY = "solid" "copy",
    ICON_PASTE = "solid" "paste",
    ICON_SCISSORS = "solid" "scissors",
    ICON_FLOPPY_DISK = "solid" "floppy-disk",
    ICON_FILE = "solid" "file",
    ICON_FILE_LINES = "solid" "file-lines",
    ICON_FILE_CODE = "solid" "file-code",
    ICON_FOLDER = "solid" "folder",
    ICON_FOLDER_OPEN = "solid" "folder-open",
    ICON_IMAGE = "solid" "image",
    ICON_CALENDAR = "solid" "calendar",
    ICON_CALENDAR_DAYS = "solid" "calendar-days",
    ICON_CLOCK = "solid" "clock",
    // People and messaging.
    ICON_USER = "solid" "user",
    ICON_USERS = "solid" "users",
    ICON_CIRCLE_USER = "solid" "circle-user",
    ICON_RIGHT_FROM_BRACKET = "solid" "right-from-bracket",
    ICON_RIGHT_TO_BRACKET = "solid" "right-to-bracket",
    ICON_ENVELOPE = "solid" "envelope",
    ICON_INBOX = "solid" "inbox",
    ICON_PAPER_PLANE = "solid" "paper-plane",
    ICON_COMMENT = "solid" "comment",
    ICON_COMMENTS = "solid" "comments",
    ICON_MESSAGE = "solid" "message",
    ICON_AT = "solid" "at",
    ICON_PHONE = "solid" "phone",
    ICON_VIDEO = "solid" "video",
    ICON_MICROPHONE = "solid" "microphone",
    ICON_MICROPHONE_SLASH = "solid" "microphone-slash",
    ICON_FACE_SMILE = "solid" "face-smile",
    ICON_REPLY = "solid" "reply",
    ICON_REPLY_ALL = "solid" "reply-all",
    ICON_SHARE = "solid" "share",
    ICON_HASHTAG = "solid" "hashtag",
    // Text formatting.
    ICON_BOLD = "solid" "bold",
    ICON_ITALIC = "solid" "italic",
    ICON_UNDERLINE = "solid" "underline",
    ICON_STRIKETHROUGH = "solid" "strikethrough",
    ICON_HEADING = "solid" "heading",
    ICON_LIST = "solid" "list",
    ICON_LIST_UL = "solid" "list-ul",
    ICON_LIST_OL = "solid" "list-ol",
    ICON_LIST_CHECK = "solid" "list-check",
    ICON_ALIGN_LEFT = "solid" "align-left",
    ICON_ALIGN_CENTER = "solid" "align-center",
    ICON_ALIGN_RIGHT = "solid" "align-right",
    ICON_ALIGN_JUSTIFY = "solid" "align-justify",
    ICON_INDENT = "solid" "indent",
    ICON_OUTDENT = "solid" "outdent",
    ICON_QUOTE_LEFT = "solid" "quote-left",
    ICON_CODE = "solid" "code",
    ICON_TABLE = "solid" "table",
    // Development.
    ICON_TERMINAL = "solid" "terminal",
    ICON_CODE_BRANCH = "solid" "code-branch",
    ICON_CODE_MERGE = "solid" "code-merge",
    ICON_CODE_COMMIT = "solid" "code-commit",
    ICON_CODE_PULL_REQUEST = "solid" "code-pull-request",
    ICON_BUG = "solid" "bug",
    ICON_PLAY = "solid" "play",
    ICON_PAUSE = "solid" "pause",
    ICON_STOP = "solid" "stop",
    ICON_DATABASE = "solid" "database",
    ICON_WRENCH = "solid" "wrench",
    ICON_GITHUB = "brands" "github",
    ICON_GIT_ALT = "brands" "git-alt",
}

/// The property for the box the icon is centered in: unset for 1.25em by 1em, `auto`
/// to fit the icon's width, `square` for 1.25em by 1.25em, or `roomy` for 1.5em by
/// 1.5em.  It scales with the font size.
pub const ICON_PROP_CANVAS: &str = "canvas";

/// The property for whether the icon is as wide as its image, cropped: a Boolean.
pub const ICON_PROP_AUTO_WIDTH: &str = "autoWidth";

/// The property for a description of the icon for assistive technologies.  Without
/// one, the icon is presentational, and assistive technologies ignore it.
pub const ICON_PROP_LABEL: &str = "label";

/// The property for the icon's rotation, in degrees: a number.
pub const ICON_PROP_ROTATE: &str = "rotate";

/// The property for how the icon is flipped: `x` (horizontally), `y` (vertically), or
/// `both`.
pub const ICON_PROP_FLIP: &str = "flip";

/// The property for the icon's animation: one of Web Awesome's, such as `beat`,
/// `bounce`, `fade`, `flip`, `shake`, or `spin`.
pub const ICON_PROP_ANIMATION: &str = "animation";

/// Renders an icon as a `<wa-icon>` that draws the SVG file at `src`: the renderer of
/// each [registered](crate::register_icon) icon.
///
/// The icon's [`ICON_PROP_CANVAS`], [`ICON_PROP_AUTO_WIDTH`], [`ICON_PROP_LABEL`],
/// [`ICON_PROP_ROTATE`], [`ICON_PROP_FLIP`], and [`ICON_PROP_ANIMATION`] properties are
/// passed on when they are set, and its [`class`](retrace_dioxus::PROP_CLASS) is the
/// `wa-icon`'s.  An SVG whose shapes are filled with `currentColor`, as Font Awesome's
/// are, is drawn in the text's color.
pub fn render_icon(src: &str, element: ReadSignal<ElementRef>) -> Element {
    let element = element();
    let class = Some(element.classes("")).filter(|class| !class.is_empty());
    rsx! {
        wa-icon {
            class,
            src,
            canvas: text_attribute(&element, ICON_PROP_CANVAS),
            "auto-width": flag_attribute(&element, ICON_PROP_AUTO_WIDTH),
            label: text_attribute(&element, ICON_PROP_LABEL),
            rotate: text_attribute(&element, ICON_PROP_ROTATE),
            flip: text_attribute(&element, ICON_PROP_FLIP),
            animation: text_attribute(&element, ICON_PROP_ANIMATION),
        }
    }
}

/// The renderer of an icon whose SVG file is at `src`, an asset's string, which is
/// rendered as its [`asset_url`](retrace_dioxus::asset_url).
pub(crate) fn icon_renderer(src: String) -> retrace_dioxus::DioxusRetraceRenderer {
    let src: Arc<str> = retrace_dioxus::asset_url(src).into();
    Arc::new(move |_iface, _style, element| render_icon(&src, element))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without the Dioxus CLI, the folder is the vendored one in the crate's directory,
    /// and has every vendored icon.
    #[test]
    fn every_vendored_icon_is_in_the_vendored_folder() {
        let folder = std::path::PathBuf::from(icons_base_url());
        assert!(folder.ends_with("vendor/icons"), "{folder:?}");
        for (name, _) in VENDORED_ICONS {
            assert!(
                std::path::Path::new(&vendored_icon_url(name)).is_file(),
                "{name}"
            );
        }
    }

    #[test]
    fn the_vendored_icons_have_different_names() {
        let mut names: Vec<_> = VENDORED_ICONS.iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), VENDORED_ICONS.len());
    }
}
