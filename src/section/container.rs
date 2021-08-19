use druid::widget::{CrossAxisAlignment, Flex};
use druid::{Color, Widget, WidgetExt};

use crate::section::directory_tree;
use crate::section::editor;

use crate::model::app;

pub fn build_container() -> impl Widget<app::AppState> {
    // Main Container
    let mut main_container = Flex::column();
    main_container.set_cross_axis_alignment(CrossAxisAlignment::Start);
    main_container.set_must_fill_main_axis(true);

    // Row
    let mut row = Flex::row();
    row.set_cross_axis_alignment(CrossAxisAlignment::Start);
    row.set_must_fill_main_axis(true);

    // Directory Tree
    row.add_child(
        directory_tree::build_directory_tree(),
    );

    // Editor
    row.add_flex_child(
        editor::build_editor(),
        1.0,
    );

    main_container.add_flex_child(row, 1.0);

    main_container.background(Color::rgb8(0xcc, 0xcc, 0xcc))
}