//! Port of the spirit of lipgloss's README example: a styled, bordered box.

use lipgloss_rs::{border, Color, Style};

fn main() {
    let style = Style::new()
        .bold(true)
        .foreground(Color::parse("#FAFAFA"))
        .background(Color::parse("#7D56F4"))
        .padding(&[1, 3])
        .margin(&[1, 2])
        .border(border::rounded_border(), &[]);

    println!("{}", style.render(&["Hello, kitty."]));
}
