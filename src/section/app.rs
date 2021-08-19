use druid::widget::{Flex, CrossAxisAlignment};
use druid::{Widget, WidgetExt};

use crate::section::header;
use crate::section::container;
use crate::section::bottom;
use crate::model::app;

pub fn build_app() -> impl Widget<app::AppState> {
    // Main Container
    let mut main_container = Flex::column();
    main_container.set_cross_axis_alignment(CrossAxisAlignment::Start);

    // Header
    main_container.add_child(
        header::build_header(),
    );

    // Body
    main_container.add_flex_child(
        container::build_container(),
        1.0
    );

    // Bottom
    main_container.add_child(
        bottom::build_bottom(),
    );

    main_container
        .debug_paint_layout() // Debug Propouse
}