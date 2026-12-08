use super::grid_state::{KittyImageChunk, VirtualPlacement};
use super::store::ScaledImageKey;
use crate::panes::terminal_character::{AnsiCode, NamedColor, TerminalCharacter};
use zellij_utils::pane_size::SizeInPixels;

pub const PLACEHOLDER: char = '\u{10EEEE}';

// kitty's rowcolumn-diacritics.txt: the n-th entry encodes the number n.
const DIACRITICS: [u32; 297] = [
    0x305, 0x30D, 0x30E, 0x310, 0x312, 0x33D, 0x33E, 0x33F, 0x346, 0x34A, 0x34B, 0x34C, 0x350,
    0x351, 0x352, 0x357, 0x35B, 0x363, 0x364, 0x365, 0x366, 0x367, 0x368, 0x369, 0x36A, 0x36B,
    0x36C, 0x36D, 0x36E, 0x36F, 0x483, 0x484, 0x485, 0x486, 0x487, 0x592, 0x593, 0x594, 0x595,
    0x597, 0x598, 0x599, 0x59C, 0x59D, 0x59E, 0x59F, 0x5A0, 0x5A1, 0x5A8, 0x5A9, 0x5AB, 0x5AC,
    0x5AF, 0x5C4, 0x610, 0x611, 0x612, 0x613, 0x614, 0x615, 0x616, 0x617, 0x657, 0x658, 0x659,
    0x65A, 0x65B, 0x65D, 0x65E, 0x6D6, 0x6D7, 0x6D8, 0x6D9, 0x6DA, 0x6DB, 0x6DC, 0x6DF, 0x6E0,
    0x6E1, 0x6E2, 0x6E4, 0x6E7, 0x6E8, 0x6EB, 0x6EC, 0x730, 0x732, 0x733, 0x735, 0x736, 0x73A,
    0x73D, 0x73F, 0x740, 0x741, 0x743, 0x745, 0x747, 0x749, 0x74A, 0x7EB, 0x7EC, 0x7ED, 0x7EE,
    0x7EF, 0x7F0, 0x7F1, 0x7F3, 0x816, 0x817, 0x818, 0x819, 0x81B, 0x81C, 0x81D, 0x81E, 0x81F,
    0x820, 0x821, 0x822, 0x823, 0x825, 0x826, 0x827, 0x829, 0x82A, 0x82B, 0x82C, 0x82D, 0x951,
    0x953, 0x954, 0xF82, 0xF83, 0xF86, 0xF87, 0x135D, 0x135E, 0x135F, 0x17DD, 0x193A, 0x1A17,
    0x1A75, 0x1A76, 0x1A77, 0x1A78, 0x1A79, 0x1A7A, 0x1A7B, 0x1A7C, 0x1B6B, 0x1B6D, 0x1B6E, 0x1B6F,
    0x1B70, 0x1B71, 0x1B72, 0x1B73, 0x1CD0, 0x1CD1, 0x1CD2, 0x1CDA, 0x1CDB, 0x1CE0, 0x1DC0, 0x1DC1,
    0x1DC3, 0x1DC4, 0x1DC5, 0x1DC6, 0x1DC7, 0x1DC8, 0x1DC9, 0x1DCB, 0x1DCC, 0x1DD1, 0x1DD2, 0x1DD3,
    0x1DD4, 0x1DD5, 0x1DD6, 0x1DD7, 0x1DD8, 0x1DD9, 0x1DDA, 0x1DDB, 0x1DDC, 0x1DDD, 0x1DDE, 0x1DDF,
    0x1DE0, 0x1DE1, 0x1DE2, 0x1DE3, 0x1DE4, 0x1DE5, 0x1DE6, 0x1DFE, 0x20D0, 0x20D1, 0x20D4, 0x20D5,
    0x20D6, 0x20D7, 0x20DB, 0x20DC, 0x20E1, 0x20E7, 0x20E9, 0x20F0, 0x2CEF, 0x2CF0, 0x2CF1, 0x2DE0,
    0x2DE1, 0x2DE2, 0x2DE3, 0x2DE4, 0x2DE5, 0x2DE6, 0x2DE7, 0x2DE8, 0x2DE9, 0x2DEA, 0x2DEB, 0x2DEC,
    0x2DED, 0x2DEE, 0x2DEF, 0x2DF0, 0x2DF1, 0x2DF2, 0x2DF3, 0x2DF4, 0x2DF5, 0x2DF6, 0x2DF7, 0x2DF8,
    0x2DF9, 0x2DFA, 0x2DFB, 0x2DFC, 0x2DFD, 0x2DFE, 0x2DFF, 0xA66F, 0xA67C, 0xA67D, 0xA6F0, 0xA6F1,
    0xA8E0, 0xA8E1, 0xA8E2, 0xA8E3, 0xA8E4, 0xA8E5, 0xA8E6, 0xA8E7, 0xA8E8, 0xA8E9, 0xA8EA, 0xA8EB,
    0xA8EC, 0xA8ED, 0xA8EE, 0xA8EF, 0xA8F0, 0xA8F1, 0xAAB0, 0xAAB2, 0xAAB3, 0xAAB7, 0xAAB8, 0xAABE,
    0xAABF, 0xAAC1, 0xFE20, 0xFE21, 0xFE22, 0xFE23, 0xFE24, 0xFE25, 0xFE26, 0x10A0F, 0x10A38,
    0x1D185, 0x1D186, 0x1D187, 0x1D188, 0x1D189, 0x1D1AA, 0x1D1AB, 0x1D1AC, 0x1D1AD, 0x1D242,
    0x1D243, 0x1D244,
];

fn diacritic_value(c: char) -> Option<u32> {
    DIACRITICS.binary_search(&(c as u32)).ok().map(|i| i as u32)
}

fn named_color_index(color: NamedColor) -> u32 {
    match color {
        NamedColor::Black => 0,
        NamedColor::Red => 1,
        NamedColor::Green => 2,
        NamedColor::Yellow => 3,
        NamedColor::Blue => 4,
        NamedColor::Magenta => 5,
        NamedColor::Cyan => 6,
        NamedColor::White => 7,
        NamedColor::BrightBlack => 8,
        NamedColor::BrightRed => 9,
        NamedColor::BrightGreen => 10,
        NamedColor::BrightYellow => 11,
        NamedColor::BrightBlue => 12,
        NamedColor::BrightMagenta => 13,
        NamedColor::BrightCyan => 14,
        NamedColor::BrightWhite => 15,
    }
}

fn color_value(code: &AnsiCode) -> Option<u32> {
    match code {
        AnsiCode::RgbCode((r, g, b)) => Some(((*r as u32) << 16) | ((*g as u32) << 8) | *b as u32),
        AnsiCode::ColorIndex(index) => Some(*index as u32),
        AnsiCode::NamedColor(color) => Some(named_color_index(*color)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaceholderCell {
    pub image_id: u32,
    pub placement_id: u32,
    pub row: u32,
    pub col: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaceholderRun {
    pub x: usize,
    pub y: usize,
    pub first: PlaceholderCell,
    pub len: usize,
}

// `left` is the placeholder directly to the left, from which omitted row/column marks are inherited.
fn parse_cell(cell: &TerminalCharacter, left: Option<PlaceholderCell>) -> Option<PlaceholderCell> {
    if cell.character != PLACEHOLDER {
        return None;
    }
    let mut image_id = color_value(cell.styles.foreground.as_ref()?)?;
    let placement_id = cell
        .styles
        .underline_color
        .as_ref()
        .and_then(color_value)
        .unwrap_or(0);
    let mut marks = [None; 3];
    let mut seen = 0;
    let mut is_base = true;
    cell.for_each_char(|c| {
        if is_base {
            is_base = false;
        } else if seen < marks.len() {
            marks[seen] = diacritic_value(c);
            seen += 1;
        }
    });
    if let Some(high_byte) = marks[2] {
        image_id |= (high_byte & 0xff) << 24;
    }
    let left = left.filter(|l| l.image_id == image_id && l.placement_id == placement_id);
    let (row, col) = match (marks[0], marks[1]) {
        (Some(row), Some(col)) => (row, col),
        (Some(row), None) => match left.filter(|l| l.row == row) {
            Some(l) => (row, l.col + 1),
            None => (row, 0),
        },
        _ => match left {
            Some(l) => (l.row, l.col + 1),
            None => (0, 0),
        },
    };
    Some(PlaceholderCell {
        image_id,
        placement_id,
        row,
        col,
    })
}

pub fn runs_in_row(cells: &[TerminalCharacter], y: usize) -> Vec<PlaceholderRun> {
    let mut runs: Vec<PlaceholderRun> = Vec::new();
    let mut column = 0;
    let mut left: Option<PlaceholderCell> = None;
    for cell in cells {
        let parsed = parse_cell(cell, left);
        if let Some(parsed) = parsed {
            let extends = runs.last().map_or(false, |run| {
                let last = run.first.col + run.len as u32 - 1;
                run.y == y
                    && run.x + run.len == column
                    && run.first.image_id == parsed.image_id
                    && run.first.placement_id == parsed.placement_id
                    && run.first.row == parsed.row
                    && last + 1 == parsed.col
            });
            if extends {
                if let Some(run) = runs.last_mut() {
                    run.len += 1;
                }
            } else {
                runs.push(PlaceholderRun {
                    x: column,
                    y,
                    first: parsed,
                    len: 1,
                });
            }
        }
        left = parsed;
        column += cell.width();
    }
    runs
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunGeometry {
    pub scaled_size: (usize, usize),
    pub cell_dx: usize,
    pub cell_offset: (usize, usize),
    pub source: (usize, usize, usize, usize),
}

// kitty fits the image inside the placement's columns x rows box, keeping its aspect ratio, centred.
pub fn run_geometry(
    run: &PlaceholderRun,
    placement: &VirtualPlacement,
    image_size: (usize, usize),
    cell: SizeInPixels,
) -> Option<RunGeometry> {
    let (image_w, image_h) = image_size;
    if image_w == 0 || image_h == 0 {
        return None;
    }
    let box_w = placement.cols as usize * cell.width;
    let box_h = placement.rows as usize * cell.height;
    let scale = f64::min(box_w as f64 / image_w as f64, box_h as f64 / image_h as f64);
    let scaled_w = ((image_w as f64 * scale).round() as usize).clamp(1, box_w.max(1));
    let scaled_h = ((image_h as f64 * scale).round() as usize).clamp(1, box_h.max(1));
    let image_left = (box_w - scaled_w.min(box_w)) / 2;
    let image_top = (box_h - scaled_h.min(box_h)) / 2;
    let run_left = run.first.col as usize * cell.width;
    let run_right = run_left + run.len * cell.width;
    let run_top = run.first.row as usize * cell.height;
    let run_bottom = run_top + cell.height;
    let left = image_left.max(run_left);
    let right = (image_left + scaled_w).min(run_right);
    let top = image_top.max(run_top);
    let bottom = (image_top + scaled_h).min(run_bottom);
    if right <= left || bottom <= top {
        return None;
    }
    Some(RunGeometry {
        scaled_size: (scaled_w, scaled_h),
        cell_dx: (left - run_left) / cell.width,
        cell_offset: ((left - run_left) % cell.width, top - run_top),
        source: (
            left - image_left,
            top - image_top,
            right - left,
            bottom - top,
        ),
    })
}

pub fn placeholder_placement_uid(image_id: u32, placement_id: u32) -> u64 {
    (1 << 63) | ((image_id as u64 & 0x7fff_ffff) << 32) | placement_id as u64
}

pub fn chunk_from_geometry(
    run: &PlaceholderRun,
    geometry: &RunGeometry,
    internal_image_id: u64,
    full_image: crate::panes::sixel::PixelRect,
    x_offset: usize,
    y_offset: usize,
) -> KittyImageChunk {
    KittyImageChunk {
        cell_x: x_offset + run.x + geometry.cell_dx,
        cell_y: y_offset + run.y,
        internal_image_id,
        source_px_x: geometry.source.0,
        source_px_y: geometry.source.1,
        source_px_width: geometry.source.2,
        source_px_height: geometry.source.3,
        cell_offset_x: geometry.cell_offset.0 as u32,
        cell_offset_y: geometry.cell_offset.1 as u32,
        z_index: 0,
        scaled_image: Some(ScaledImageKey {
            source: full_image,
            size: geometry.scaled_size,
        }),
        placement_uid: placeholder_placement_uid(run.first.image_id, run.first.placement_id),
    }
}

#[cfg(test)]
#[path = "./unit/placeholder_tests.rs"]
mod placeholder_tests;
