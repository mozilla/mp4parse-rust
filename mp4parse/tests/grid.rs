use mp4parse::{read_avif, read_avif_with_grid, ParseStrictness};

#[test]
fn cropped_grid_uses_descriptor_dimensions_and_reference_order() {
    let original = include_bytes!("opaque-grid-edge.avif").as_slice();
    let read = |mut bytes: &[u8]| read_avif_with_grid(&mut bytes, ParseStrictness::Normal).unwrap();
    let reference = read(original);
    for source in [original, include_bytes!("grid-idat32.avif").as_slice()] {
        let context = read(source);
        let g = context.primary_grid().unwrap();
        assert_eq!(
            (
                g.columns,
                g.rows,
                g.width,
                g.height,
                g.cell_width,
                g.cell_height
            ),
            (2, 2, 120, 116, 64, 64)
        );
        for index in 0..4 {
            assert_eq!(
                context.grid_cell(index).unwrap(),
                reference.grid_cell(index).unwrap()
            );
        }
        assert!(context.grid_cell(4).is_none());
    }
    let repeat = read(include_bytes!("grid-repeat.avif"));
    assert_eq!(
        repeat.grid_cell(3).unwrap(),
        reference.grid_cell(0).unwrap()
    );
    assert_ne!(
        repeat.grid_cell(3).unwrap(),
        reference.grid_cell(3).unwrap()
    );
    assert!(read_avif(&mut &*original, ParseStrictness::Normal)
        .unwrap()
        .primary_item_coded_data()
        .is_none());
}

#[test]
fn ordinary_image_keeps_its_primary_payload() {
    let input = include_bytes!("../../mp4parse_capi/tests/no_edts.avif").as_slice();
    let before = read_avif(&mut &*input, ParseStrictness::Normal).unwrap();
    let after = read_avif_with_grid(&mut &*input, ParseStrictness::Normal).unwrap();
    assert!(before.primary_item_coded_data().is_some());
    assert_eq!(
        after.primary_item_coded_data(),
        before.primary_item_coded_data()
    );
    assert!(after.primary_grid().is_none());
}

#[test]
fn single_row_with_implicit_extent_preserves_order() {
    let input = include_bytes!("grid-row-idat.avif").as_slice();
    let grid = read_avif_with_grid(&mut &*input, ParseStrictness::Normal).unwrap();
    let layout = grid.primary_grid().unwrap();
    assert_eq!(
        (layout.columns, layout.rows, layout.width, layout.height),
        (4, 1, 241, 63)
    );
    assert!(!grid.unsupported_features.contains(mp4parse::Feature::Grid));
    assert!(grid.primary_item_is_present());
    assert!(grid.primary_item_extents().is_none());
    assert!(grid.primary_item_construction_method().is_none());
    assert_eq!(grid.grid_cell(0).unwrap(), grid.grid_cell(3).unwrap());
    assert_ne!(grid.grid_cell(0).unwrap(), grid.grid_cell(1).unwrap());
}

#[test]
fn descriptor_width_matches_its_spatial_extents() {
    let mut input = include_bytes!("grid-row-idat.avif").to_vec();
    let descriptor = input.windows(4).position(|b| b == b"idat").unwrap() + 4;
    input[descriptor + 1] |= 0x80;
    assert!(read_avif_with_grid(&mut &input[..], ParseStrictness::Normal).is_ok());
    input[descriptor + 4..descriptor + 8].copy_from_slice(&240u32.to_be_bytes());
    assert!(read_avif_with_grid(&mut &input[..], ParseStrictness::Normal).is_err());
}
