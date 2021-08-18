use druid::widget::{Flex, Label};
use druid::{Widget, WidgetExt};

pub fn build_bottom() -> impl Widget<u32> {
    let mut header = Flex::row();
    header.add_child(
        Label::new("[| ] - File is untracked, Line 7, Column 19")
            .padding(2.)
            .center(),
    );

    header.add_flex_spacer(1.0);
    header.fix_height(20.0)
}