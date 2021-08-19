use druid::widget::{CrossAxisAlignment, Flex};
use druid::{Color, Widget, WidgetExt};

mod title;

use crate::model::app;

pub fn build_directory_tree() -> impl Widget<app::AppState> {
    // Main Container
    let mut main_container = Flex::column();
    main_container.set_cross_axis_alignment(CrossAxisAlignment::Start);
    main_container.set_must_fill_main_axis(true);

    // Title
    main_container.add_child(
        title::build_title(),
    );

    main_container.fix_width(250.0)
        .background(Color::rgb8(0x44, 0x44, 0x44))
}