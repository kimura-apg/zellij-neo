use super::*;
use zellij_utils::pane_size::SizeInPixels;

const CELL: SizeInPixels = SizeInPixels {
    width: 10,
    height: 20,
};

fn run(row: u32, col: u32, len: usize) -> PlaceholderRun {
    PlaceholderRun {
        x: 3,
        y: 5,
        first: PlaceholderCell {
            image_id: 7,
            placement_id: 1,
            row,
            col,
        },
        len,
    }
}

fn placement(cols: u16, rows: u16) -> VirtualPlacement {
    VirtualPlacement {
        internal_id: 1,
        cols,
        rows,
    }
}

#[test]
fn an_image_matching_the_box_is_sliced_cell_for_cell() {
    let geometry = run_geometry(&run(1, 0, 2), &placement(2, 2), (20, 40), CELL).unwrap();
    assert_eq!(geometry.scaled_size, (20, 40));
    assert_eq!(geometry.cell_dx, 0);
    assert_eq!(geometry.cell_offset, (0, 0));
    assert_eq!(geometry.source, (0, 20, 20, 20));
}

#[test]
fn a_wide_image_is_centred_vertically_in_the_box() {
    // 40x10 px in a 20x40 px box: scaled to 20x5, top edge at (40 - 5) / 2 = 17.
    let top_row = run_geometry(&run(0, 0, 2), &placement(2, 2), (40, 10), CELL).unwrap();
    assert_eq!(top_row.scaled_size, (20, 5));
    assert_eq!(top_row.cell_offset, (0, 17));
    assert_eq!(top_row.source, (0, 0, 20, 3));
    let bottom_row = run_geometry(&run(1, 0, 2), &placement(2, 2), (40, 10), CELL).unwrap();
    assert_eq!(bottom_row.cell_offset, (0, 0));
    assert_eq!(bottom_row.source, (0, 3, 20, 2));
}

#[test]
fn a_cell_outside_the_scaled_image_draws_nothing() {
    // A 10x40 px image in a 40x40 px box spans x = 15..25, so column 3 (x = 30..40) is empty.
    assert_eq!(
        run_geometry(&run(0, 3, 1), &placement(4, 2), (10, 40), CELL),
        None
    );
}

#[test]
fn a_run_starting_past_the_image_edge_moves_to_the_first_drawn_cell() {
    // 10x40 px image in a 40x40 px box starts at x = 15, inside the second column.
    let geometry = run_geometry(&run(0, 0, 4), &placement(4, 2), (10, 40), CELL).unwrap();
    assert_eq!(geometry.cell_dx, 1);
    assert_eq!(geometry.cell_offset.0, 5);
    assert_eq!(geometry.source.0, 0);
    assert_eq!(geometry.source.2, 10);
}

#[test]
fn diacritics_encode_the_row_and_column_in_table_order() {
    assert_eq!(diacritic_value('\u{305}'), Some(0));
    assert_eq!(diacritic_value('\u{30D}'), Some(1));
    assert_eq!(diacritic_value('\u{1D244}'), Some(296));
    assert_eq!(diacritic_value('\u{300}'), None);
}
