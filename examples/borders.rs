//! Shows several border presets and a gradient (blended) border.

use lipgloss_rs::{border, Color, Style};

fn main() {
    let presets: [(&str, border::Border); 4] = [
        ("normal", border::normal_border()),
        ("rounded", border::rounded_border()),
        ("thick", border::thick_border()),
        ("double", border::double_border()),
    ];

    for (name, b) in presets {
        let s = Style::new()
            .border(b, &[])
            .padding(&[0, 1])
            .render(&[name]);
        println!("{}\n", s);
    }

    // Blended (gradient) border foreground.
    let blended = Style::new()
        .border(border::rounded_border(), &[])
        .padding(&[1, 4])
        .border_foreground_blend(&[
            Color::parse("#00FA68"),
            Color::parse("#9900FF"),
            Color::parse("#ED5353"),
            Color::parse("#9900FF"),
            Color::parse("#00FA68"),
        ])
        .render(&["gradient border"]);
    println!("{}", blended);
}
