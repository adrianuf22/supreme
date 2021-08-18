use druid::widget::{Flex, CrossAxisAlignment};
use druid::{Widget, WidgetExt};

use crate::section::header;
use crate::section::body;
use crate::section::bottom;

pub fn build_app() -> impl Widget<u32> {
    // Main Container
    let mut container = Flex::column();
    container.set_cross_axis_alignment(CrossAxisAlignment::Start);

    // Header
    container.add_child(
        header::build_header(),
    );

    // Body
    container.add_flex_child(
        body::build_body(),
        1.0
    );

    // Bottom
    container.add_child(
        bottom::build_bottom(),
    );
    
    container.debug_paint_layout() // Debug Propouse
}