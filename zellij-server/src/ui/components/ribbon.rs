use super::{text::stringify_text, Coordinates, Text};
use crate::panes::terminal_character::{AnsiCode, CharacterStyles, RESET_STYLES};
use zellij_utils::data::{PaletteColor, Style, StyleDeclaration};

static ARROW_SEPARATOR: &str = "";

pub fn ribbon(
    content: Text,
    style: &Style,
    arrow_fonts: bool,
    component_coordinates: Option<Coordinates>,
) -> Vec<u8> {
    let colors = style.colors;
    let background = colors.text_unselected.background;
    if content.disabled {
        let declaration = colors.ribbon_unselected;
        let disabled_content = content.into_disabled();
        let (first_arrow_styles, text_style, last_arrow_styles) = (
            character_style(background, declaration.background),
            RESET_STYLES
                .foreground(Some(declaration.base.into()))
                .background(Some(declaration.background.into()))
                .italic(Some(AnsiCode::On)),
            character_style(declaration.background, background),
        );
        let (arrow, padding) = if arrow_fonts {
            (ARROW_SEPARATOR, Some(4))
        } else {
            ("", None)
        };
        let (text, _text_width) = stringify_text(
            &disabled_content,
            padding,
            &component_coordinates,
            &declaration,
            &colors,
            text_style,
        );
        let mut stringified = component_coordinates
            .map(|c| c.to_string())
            .unwrap_or_else(|| String::new());
        stringified.push_str(&format!(
            "{}{}{}{} {} {}{}{}",
            RESET_STYLES,
            first_arrow_styles,
            arrow,
            text_style,
            text,
            last_arrow_styles,
            arrow,
            RESET_STYLES
        ));
        return stringified.as_bytes().to_vec();
    }
    let flags = content.ribbon_flags;
    let declaration = if flags.overflow {
        StyleDeclaration {
            background: colors.text_selected.emphasis_0,
            ..colors.ribbon_unselected
        }
    } else if flags.alternate {
        StyleDeclaration {
            background: if arrow_fonts {
                colors.ribbon_unselected.background
            } else {
                colors.ribbon_unselected.base
            },
            ..colors.ribbon_unselected
        }
    } else if flags.hovered {
        colors.ribbon_hover_style()
    } else if content.selected && flags.anchored {
        anchored_selected_declaration(&colors)
    } else if content.selected {
        colors.ribbon_selected
    } else {
        colors.ribbon_unselected
    };
    let (first_arrow_styles, text_style, last_arrow_styles) = (
        character_style(background, declaration.background),
        character_style(declaration.base, declaration.background),
        character_style(declaration.background, background),
    );

    let (arrow, padding) = match (arrow_fonts, flags.unpadded) {
        (true, false) => (ARROW_SEPARATOR, Some(4)),
        (true, true) => (ARROW_SEPARATOR, Some(2)),
        (false, false) => ("", None),
        (false, true) => ("", None),
    };
    let space = if flags.unpadded { "" } else { " " };
    let first_arrow = if flags.open_start { "" } else { arrow };
    let padding = if flags.open_start && arrow_fonts {
        padding.map(|padding| padding - 1)
    } else {
        padding
    };

    let (text, _text_width) = stringify_text(
        &content,
        padding,
        &component_coordinates,
        &declaration,
        &colors,
        text_style,
    );
    let mut stringified = component_coordinates
        .map(|c| c.to_string())
        .unwrap_or_else(|| String::new());
    stringified.push_str(&format!(
        "{}{}{}{}{}{}{}{}{}{}",
        RESET_STYLES,
        first_arrow_styles,
        first_arrow,
        text_style,
        space,
        text,
        space,
        last_arrow_styles,
        arrow,
        RESET_STYLES
    ));
    stringified.as_bytes().to_vec()
}

// 65% of the selected colour, so a tab that holds focus only through a nested session stands out from the plain selected tab.
const ANCHORED_DEPTH_PERCENT: u16 = 65;

fn luminance((r, g, b): (u8, u8, u8)) -> u32 {
    2126 * r as u32 + 7152 * g as u32 + 722 * b as u32
}

fn anchored_selected_declaration(colors: &zellij_utils::data::Styling) -> StyleDeclaration {
    let selected = colors.ribbon_selected;
    let PaletteColor::Rgb((r, g, b)) = selected.background else {
        return selected;
    };
    let deepen = |channel: u8| (channel as u16 * ANCHORED_DEPTH_PERCENT / 100) as u8;
    let background = (deepen(r), deepen(g), deepen(b));
    let base = match (selected.base, colors.text_unselected.base) {
        (PaletteColor::Rgb(own), PaletteColor::Rgb(light))
            if luminance(light).abs_diff(luminance(background))
                > luminance(own).abs_diff(luminance(background)) =>
        {
            PaletteColor::Rgb(light)
        },
        _ => selected.base,
    };
    StyleDeclaration {
        background: PaletteColor::Rgb(background),
        base,
        ..selected
    }
}

#[cfg(test)]
mod anchored_tests {
    use super::*;
    use zellij_utils::data::Styling;

    #[test]
    fn the_anchored_background_is_a_deeper_shade_of_the_selected_one() {
        let mut colors = Styling::default();
        colors.ribbon_selected.background = PaletteColor::Rgb((200, 100, 50));
        let declaration = anchored_selected_declaration(&colors);
        assert_eq!(declaration.background, PaletteColor::Rgb((130, 65, 32)));
    }

    #[test]
    fn text_switches_to_the_light_colour_when_the_deeper_background_would_swallow_it() {
        let mut colors = Styling::default();
        colors.ribbon_selected.background = PaletteColor::Rgb((100, 200, 100));
        colors.ribbon_selected.base = PaletteColor::Rgb((20, 20, 30));
        colors.text_unselected.base = PaletteColor::Rgb((230, 230, 240));
        let declaration = anchored_selected_declaration(&colors);
        assert_eq!(declaration.base, PaletteColor::Rgb((230, 230, 240)));
    }

    #[test]
    fn the_k_flag_a_plugin_sends_parses_as_anchored() {
        let mut serialized = String::from("xk104,105");
        let parsed =
            crate::ui::components::text::parse_text_params(std::iter::once(&mut serialized));
        assert!(parsed[0].selected && parsed[0].ribbon_flags.anchored);
    }

    #[test]
    fn a_palette_index_colour_is_left_unchanged() {
        let mut colors = Styling::default();
        colors.ribbon_selected.background = PaletteColor::EightBit(2);
        assert_eq!(
            anchored_selected_declaration(&colors),
            colors.ribbon_selected
        );
    }
}

pub fn mode_separator(label: Text, style: &Style, arrow_fonts: bool) -> Vec<u8> {
    let colors = style.colors;
    let separator = if arrow_fonts { ARROW_SEPARATOR } else { " " };
    let mut stringified = String::new();
    if label.disabled {
        let dimmed = RESET_STYLES
            .foreground(Some(colors.text_unselected.base.into()))
            .background(Some(colors.text_unselected.background.into()))
            .italic(Some(AnsiCode::On));
        if !label.text.is_empty() {
            stringified.push_str(&format!("{} {} ", dimmed, label.text));
        }
        stringified.push_str(&format!("{}{} {}", dimmed, separator, separator));
    } else {
        let emphasis = colors.text_unselected.emphasis_0;
        let ribbon_text = colors.ribbon_selected.base;
        if !label.text.is_empty() {
            stringified.push_str(&format!(
                "{} {} ",
                character_style(emphasis, ribbon_text),
                label.text
            ));
        }
        stringified.push_str(&format!(
            "{}{}{} {}{}",
            character_style(ribbon_text, emphasis),
            separator,
            character_style(emphasis, emphasis),
            character_style(emphasis, ribbon_text),
            separator
        ));
    }
    stringified.push_str(&RESET_STYLES.to_string());
    stringified.as_bytes().to_vec()
}

fn character_style(foreground: PaletteColor, background: PaletteColor) -> CharacterStyles {
    RESET_STYLES
        .foreground(Some(foreground.into()))
        .background(Some(background.into()))
        .bold(Some(AnsiCode::On))
}
