use druid::widget::{CrossAxisAlignment, Flex};
use druid::{Widget};

mod header;
mod editor;

use crate::model::app;

pub fn build_editor() -> impl Widget<app::AppState> {
    // Main Container
    let mut main_container = Flex::column();
    main_container.set_cross_axis_alignment(CrossAxisAlignment::Start);
    main_container.set_must_fill_main_axis(true);

    // Editor Header
    main_container.add_child(
        header::build_header(),
    );

    // Editor Header
    main_container.add_flex_child(
        editor::build_editor(),
        1.0
    );

    main_container
}