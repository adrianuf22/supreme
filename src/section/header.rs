use druid::widget::{Flex, Label};
use druid::{Widget, WidgetExt};

pub fn build_header() -> impl Widget<u32> {
    let mut header = Flex::row();
    header.add_child(
        Label::new("File")
            .padding(5.)
            .center(),
    );
    header.add_child(
        Label::new("Edit")
            .padding(5.)
            .center(),
    );
    header.add_child(
        Label::new("Selection")
            .padding(5.)
            .center(),
    );
    header.add_child(
        Label::new("Find")
            .padding(5.)
            .center(),
    );
    header.add_child(
        Label::new("View")
            .padding(5.)
            .center(),
    );
    header.add_child(
        Label::new("Goto")
            .padding(5.)
            .center(),
    );
    header.add_child(
        Label::new("Tools")
            .padding(5.)
            .center(),
    );
    header.add_child(
        Label::new("Project")
            .padding(5.)
            .center(),
    );
    header.add_child(
        Label::new("Preferences")
            .padding(5.)
            .center(),
    );
    header.add_child(
        Label::new("Help")
            .padding(5.)
            .center(),
    );

    header.add_flex_spacer(1.0);
    header.fix_height(25.0)
}