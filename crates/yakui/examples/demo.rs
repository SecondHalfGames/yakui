use bootstrap::ExampleState;
use yakui::style::TextStyle;
use yakui::{Color, column, label, row, text, widgets::Text};
use yakui::{Vec2, button, image, use_state};

#[derive(Debug, Clone, Copy)]
enum WhichImage {
    Monkey,
    Dog,
}

pub fn run(state: &mut ExampleState) {
    let which_image = use_state(|| WhichImage::Monkey);

    let (animal, texture) = match which_image.get() {
        WhichImage::Monkey => ("monkye", state.monkey),
        WhichImage::Dog => ("dog haha good boy", state.dog),
    };

    column(|| {
        if match which_image.get() {
            WhichImage::Monkey => button("I want doggy instead"),
            WhichImage::Dog => button("I want monkey instead"),
        }
        .clicked
        {
            which_image.modify(|which_image| match which_image {
                WhichImage::Monkey => WhichImage::Dog,
                WhichImage::Dog => WhichImage::Monkey,
            });
        }

        row(|| {
            label("Hello, world!");

            Text::with_style(
                "colored text!",
                TextStyle::label().font_size(48.0).color(Color::RED),
            )
            .show();
        });

        text(96.0, format!("look it is a {animal}"));

        image(texture, Vec2::new(400.0, 400.0));
    });
}

fn main() {
    bootstrap::start(run as fn(&mut ExampleState));
}
