//! Demonstrates joining and placing blocks.

use lipgloss_rs::{
    border, join_horizontal, join_vertical, place, with_whitespace_chars, Color, Style, CENTER,
};

fn main() {
    let box_style = Style::new()
        .border(border::normal_border(), &[])
        .padding(&[1, 2])
        .foreground(Color::parse("63"));

    let a = box_style.clone().render(&["left"]);
    let b = box_style.clone().render(&["right\nside"]);

    let row = join_horizontal(CENTER, &[&a, &b]);
    let title = Style::new().bold(true).render(&["Layout demo"]);
    let stacked = join_vertical(CENTER, &[&title, &row]);

    let placed = place(
        60,
        9,
        CENTER,
        CENTER,
        &stacked,
        &[with_whitespace_chars("·")],
    );

    println!("{}", placed);
}
