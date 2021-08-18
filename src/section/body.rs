use druid::widget::{CrossAxisAlignment, Flex};
use druid::{Color, Widget, WidgetExt};

use crate::section::directory_tree;
use crate::section::editor;

pub fn build_body() -> impl Widget<u32> {
    // Container
    let mut main_container = Flex::column();
    main_container.set_cross_axis_alignment(CrossAxisAlignment::Start);
    main_container.set_must_fill_main_axis(true);

    let mut body_container = Flex::row();
    body_container.set_cross_axis_alignment(CrossAxisAlignment::Start);
    body_container.set_must_fill_main_axis(true);

    // Directory Tree
    body_container.add_child(
        directory_tree::build_directory_tree(),
    );

    // Editor
    body_container.add_flex_child(
        editor::build_editor(),
        1.0,
    );

    main_container.add_flex_child(body_container, 1.0);

    main_container.background(Color::rgb8(0xcc, 0xcc, 0xcc))
}