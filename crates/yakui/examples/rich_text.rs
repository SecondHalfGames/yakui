use std::f32::consts::TAU;

use yakui::Color;
use yakui::style::{FontFamily, TextDecoration, TextSpan, TextStyle, UnderlineStyle};
use yakui::widgets::{Pad, RenderText};

use bootstrap::ExampleState;

pub fn run(state: &mut ExampleState) {
    let style = TextStyle::label().font_size(20.0);

    let mut spans = vec![
        TextSpan::new("Rich text supports "),
        TextSpan::new("colors").color(Color::RED),
        TextSpan::new(", "),
        TextSpan::new("bold").bold(),
        TextSpan::new(", "),
        TextSpan::new("italic").italic(),
        TextSpan::new(", "),
        TextSpan::new("big").font_size(36.0),
        TextSpan::new(" and "),
        TextSpan::new("small").font_size(12.0),
        TextSpan::new(" sizes, "),
        TextSpan::new("underlines")
            .decoration(TextDecoration::default().underline(UnderlineStyle::Single)),
        TextSpan::new(", "),
        TextSpan::new("strikethroughs")
            .decoration(TextDecoration::default().strikethrough(true))
            .color(Color::GRAY),
        TextSpan::new(" and "),
        TextSpan::new("overlines (why?)").decoration(TextDecoration::default().overline(true)),
        TextSpan::new("\nLook at this "),
    ];
    spans.extend("animated rainbow text!".chars().enumerate().map(|(i, c)| {
        let hue = state.time * 0.5 - i as f32 * 0.04;
        TextSpan::new(c.to_string())
            .color(rainbow_color(hue))
            .family(FontFamily::Monospace)
    }));
    spans.push(TextSpan::new(" It's all in the same widget!"));

    Pad::all(8.0).show(|| {
        RenderText::new().show_rich(&spans, &style);
    });
}

fn rainbow_color(hue: f32) -> Color {
    let channel = |offset: f32| {
        let v = ((hue + offset) * TAU).cos() * 0.5 + 0.5;
        (v * 255.0).round() as u8
    };
    Color::rgb(channel(0.0), channel(-1.0 / 3.0), channel(-2.0 / 3.0))
}

fn main() {
    bootstrap::start(run as fn(&mut ExampleState));
}
