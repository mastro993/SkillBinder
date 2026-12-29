//! The stories of the catalog's components that are not tokens, each drawn from the kit alone.

use super::story;
use crate::avatar::avatar;
use crate::avatar_stack::avatar_stack;
use crate::breadcrumb::{breadcrumb, crumb};
use crate::card_list::card_list;
use crate::chip::{ChipTone, chip};
use crate::code_block::code_block;
use crate::diff_view::{SAMPLE, changed_files, diff_view};
use crate::empty_state::EmptyState;
use crate::header_tab::{TabState, counted_header_tab, header_tab, tab_divider};
use crate::icons::{ALERT_CIRCLE, FIRE, FOLDER, LAYERS, PLUS, PUZZLE, UPLOAD_CIRCLE};
use crate::library::AVATAR_LIMIT;
use crate::list_row::ListRow;
use crate::logo::Logo;
use crate::markdown::skill_file;
use crate::section_header::{glyph_section_header, section_header};
use crate::select_tile::SelectTile;
use crate::skill_card::skill_card;
use crate::split_button::SplitButton;
use crate::status_glyph::{Status, status_glyph};
use crate::toggle_chip::ToggleChip;
use crate::tokens::{icon, space, text as style};
use rune::{El, Icon, Pixels, col, row, text};
use rune_kit::diff::DiffState;
use rune_kit::{Button, ControlSize, Kit, Switch};

static CLAUDE: Icon = Icon::svg(
    "claude-code",
    include_str!("../../../../assets/agent-logos/claude-code.svg"),
);
static CLAUDE_COLOR: Icon = Icon::svg(
    "claude-code-color",
    include_str!("../../../../assets/agent-logos/claude-code-color.svg"),
);
static CODEX_COLOR: Icon = Icon::svg(
    "codex-color",
    include_str!("../../../../assets/agent-logos/codex-color.svg"),
);

/// A sample's lines, one row each.
fn lines(rows: impl IntoIterator<Item = El>) -> El {
    col().gap(space::LG).children(rows)
}

/// A glyph, a monochrome logo, and a color logo, the last in grayscale too.
pub(super) fn logos(k: &Kit) -> El {
    let tint = k.c.text_base;
    let each = [
        Logo::Glyph(&LAYERS).el(icon::LG, tint, false),
        Logo::Mono(&CLAUDE).el(icon::LG, tint, false),
        Logo::Color(&CLAUDE_COLOR).el(icon::LG, tint, false),
        Logo::Color(&CLAUDE_COLOR).el(icon::LG, tint, true),
    ];
    story(k, row().gap(space::XL).children(each))
}

/// A creator's avatar at each size Explore draws it, by initials, then as an image.
pub(super) fn people(k: &Kit) -> El {
    let image = Pixels::from_rgba(1, 1, vec![0, 119, 182, 255]);
    let sizes = [icon::SM, space::CONTROL_SM, space::CONTROL_MD];
    let initials = sizes.map(|size| avatar("Northwind Labs", None, size, k));
    let image = avatar("Northwind Labs", Some(&image), space::CONTROL_MD, k);
    let each = initials.into_iter().chain([image]);
    story(k, row().gap(space::MD).items_center().children(each))
}

/// Stacks of one, three, and six logos.
pub(super) fn avatars(k: &Kit) -> El {
    let all = [
        Logo::Glyph(&LAYERS),
        Logo::Color(&CLAUDE_COLOR),
        Logo::Mono(&CLAUDE),
        Logo::Color(&CODEX_COLOR),
        Logo::Glyph(&LAYERS),
        Logo::Mono(&CLAUDE),
    ];
    let stack = |count: usize| avatar_stack(&all[..count], AVATAR_LIMIT, k.c.page, k.c.hover, k);
    story(k, lines([stack(1), stack(3), stack(6)]))
}

/// One chip in each tone.
pub(super) fn chips(k: &Kit) -> El {
    let each = [
        (ChipTone::Neutral, "frontend"),
        (ChipTone::Outline, "Everyday"),
        (ChipTone::Accent, "New"),
    ]
    .map(|(tone, label)| chip(tone, [tone.label(label, k)], k));
    story(k, row().gap(space::MD).items_center().children(each))
}

/// Toggle chips off, on, dashed off, dashed on, and inert.
pub(super) fn toggle_chips(k: &Kit) -> El {
    let label = |s: &str| ChipTone::Outline.label(s, k);
    let toggle = |key: &str, on: bool| ToggleChip::new(key, on).label(key).child(label(key));
    let each = [
        toggle("off", false).build(k),
        toggle("on", true).build(k),
        toggle("dashed", false).dashed(true).build(k),
        toggle("dashed-on", true).dashed(true).build(k),
        toggle("inert", false).inert(true).build(k),
        ToggleChip::new("updates", false)
            .label("Updates")
            .child(crate::logo::Logo::Glyph(&UPLOAD_CIRCLE).el(icon::XS, k.c.text_base, false))
            .child(label("3"))
            .build(k),
    ];
    story(k, row().gap(space::MD).items_center().children(each))
}

/// A glyph in each status.
pub(super) fn status_glyphs(k: &Kit) -> El {
    let each = [
        Status::Info,
        Status::Warning,
        Status::Danger,
        Status::Success,
    ]
    .map(|status| {
        let key = format!("{status:?}");
        status_glyph(key, status, &ALERT_CIRCLE, "Changed outside SkillBinder", k)
    });
    story(k, row().gap(space::LG).children(each))
}

/// An empty state that is only its line, and one with its own logo, a description, and an action.
pub(super) fn empty_states(k: &Kit) -> El {
    let add = Button::new("Add skill").build(k);
    let logo = Logo::Color(&CLAUDE_COLOR).el(icon::LG, k.c.text_base, false);
    let full = EmptyState::media("full", logo, "No skills in atlas-web")
        .description("No agents here yet")
        .action(add);
    let sample = col()
        .w(320.0)
        .child(EmptyState::icon("bare", &FOLDER, "No skills match").build(k))
        .child(full.build(k));
    story(k, sample)
}

/// A header with and without an action, and one after a glyph.
pub(super) fn section_headers(k: &Kit) -> El {
    let add = Button::new("Add").build(k);
    let sample = col()
        .w(320.0)
        .gap(space::LG)
        .child(section_header("workspaces", "Workspaces", None, k))
        .child(section_header("agents", "Your agents", Some(add), k))
        .child(glyph_section_header("trending", &FIRE, "Trending", None, k));
    story(k, sample)
}

/// A split button, and one that does nothing now.
pub(super) fn split_buttons(k: &Kit) -> El {
    let split = |key: &str, inert: bool| {
        SplitButton::new(key, "Add skill", "More ways to add")
            .icon(&PLUS)
            .inert(inert)
            .build(k, |half| half)
    };
    let each = [split("active", false), split("inert", true)];
    story(k, row().gap(space::XL).items_center().children(each))
}

/// Tiles that pick several, on, off, and with a corner in place of the indicator, over tiles that
/// pick one of a set.
pub(super) fn select_tiles(k: &Kit) -> El {
    let logo = || {
        let logos = [Logo::Color(&CLAUDE_COLOR)];
        avatar_stack(&logos, AVATAR_LIMIT, k.c.page, k.c.page, k)
    };
    let line = |words: &str, font| text(words).font(font).color(k.c.text_muted);
    let folder = || line("~/.claude/skills", style::MONO_SM);
    let pick = |tile: SelectTile| tile.media(logo()).detail(folder(), "~/.claude/skills");
    let done = line("Connected", style::BODY_SM).color(k.c.success.fg);
    let many = [
        pick(SelectTile::checkbox("on", "Claude Code", true)).on_select(|_: &mut ()| {}),
        pick(SelectTile::checkbox("off", "Claude Code", false)).on_select(|_: &mut ()| {}),
        SelectTile::checkbox("corner", "Claude Code", true)
            .media(logo())
            .corner(done),
    ];
    let one = [("This device", true), ("The remote", false)].map(|(name, picked)| {
        SelectTile::radio(name, name, picked)
            .detail(line("Changed today", style::BODY_SM), "Changed today")
            .on_select(|_: &mut ()| {})
    });
    let tiles = |each: Vec<SelectTile>| {
        let each = each.into_iter().map(|tile| tile.build(k));
        row().w(560.0).gap(space::MD).children(each)
    };
    story(k, lines([tiles(many.into()), tiles(one.into())]))
}

/// A command to copy, and one just copied.
pub(super) fn code_blocks(k: &Kit) -> El {
    let block = |key: &str, copied: bool| {
        let on_copy = |_: &mut (), _: &mut _| {};
        code_block(key, "sudo apt install git", copied, on_copy, k)
    };
    let sample = col()
        .w(384.0)
        .gap(space::LG)
        .child(block("command", false))
        .child(block("copied", true));
    story(k, sample)
}

/// A tile as it is while active and as an inactive skill's.
pub(super) fn skill_cards(k: &Kit) -> El {
    let card = |slug: &str, faded: bool| {
        let title = text(slug.to_owned())
            .font(style::TITLE_SM)
            .color(k.c.text_base);
        let footer = chip(
            ChipTone::Neutral,
            [ChipTone::Neutral.label("frontend", k)],
            k,
        );
        let about =
            "Extracts text, tables, and form fields from PDF files, and fills and signs them.";
        skill_card(title, about, footer, faded, k)
    };
    let sample = row()
        .gap(space::LG)
        .child(col().w(240.0).child(card("pdf-tools", false)))
        .child(col().w(240.0).child(card("sql-review", true)));
    story(k, sample)
}

/// A page under one page, and one under two.
pub(super) fn breadcrumbs(k: &Kit) -> El {
    let library = || crumb("library", "Library", |_: &mut ()| {}, k);
    let plugins = crumb("plugins", "Plugins", |_: &mut ()| {}, k);
    let skill = breadcrumb([library()], "sql-review", k);
    story(
        k,
        lines([skill, breadcrumb([library(), plugins], "fstack", k)]),
    )
}

/// A skill's file: its frontmatter in a card over its text, a link, and raw HTML as written.
pub(super) fn markdown(k: &Kit) -> El {
    let source = "---\nname: pdf\ndescription: Reads and fills PDFs\n---\n# PDF\n\n\
        Read [the guide](https://example.com/guide), then run `scripts/read.py`.\n\n\
        1. Open the file.\n2. Read each page.\n\n<note>Ask before you write.</note>\n";
    story(k, skill_file::<()>("markdown", source, k))
}

/// The diff story's state: a file of each kind a patch holds.
pub(super) fn sample_diff() -> DiffState {
    changed_files(SAMPLE).into_state()
}

/// The sample patch's files.
pub(super) fn diff(state: &DiffState, k: &Kit) -> El {
    let page = col().w_full().h_full().padding(space::XL).fill(k.c.page);
    page.child(diff_view("diff", state, k))
}

/// The chosen tab, one to choose, and an inactive one.
pub(super) fn header_tabs(k: &Kit) -> El {
    let tab = |name, state| header_tab(name, state, |_: &mut (), _| {}, k).key(name);
    let count = ("plugins-count", 12);
    let plugins = counted_header_tab(
        "Plugins",
        &PUZZLE,
        count,
        TabState::Idle,
        |_: &mut (), _| {},
        k,
    );
    let tabs = row()
        .gap(space::XS)
        .items_center()
        .child(tab("All", TabState::Selected))
        .child(plugins.key("Plugins"))
        .child(tab_divider(k))
        .child(tab("Agents", TabState::Idle))
        .child(tab("Updates", TabState::Inactive));
    story(k, tabs)
}

/// A setting with a switch, an agent after its logo, a path over a command to copy, and a fact.
pub(super) fn list_rows(k: &Kit) -> El {
    let switch = Switch::new(true).label("Check automatically").hide_label();
    let connect = Button::new("Connect")
        .control_size(ControlSize::Small)
        .build(k);
    let logo = avatar_stack(&[Logo::Mono(&CLAUDE)], 1, k.c.page, k.c.page, k);
    let path = text("~/Library/SkillBinder/skills")
        .font(style::MONO_SM)
        .color(k.c.text_muted);
    let command = code_block(
        "command",
        "sudo apt install git",
        false,
        |_: &mut (), _| {},
        k,
    );
    let rows = [
        ListRow::new("check", "Check automatically")
            .detail("At launch and every hour.")
            .trailing(switch.build(k)),
        ListRow::new("agent", "Claude Code")
            .leading(logo)
            .detail("Not connected")
            .trailing(connect),
        ListRow::new("folder", "Library folder")
            .line(path)
            .under([command]),
        ListRow::new("version", "Version").fact("version-value", "0.2.0"),
    ];
    story(k, card_list(rows.map(|row| row.build(k)), k))
}
