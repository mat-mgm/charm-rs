use glamour_rs::{Style, TermRenderer};

fn main() {
    let renderer = TermRenderer::new(Style::DraculaDark).expect("style load");
    let md = "# Hello\n\nThis is **bold** and *italic* text.\n";
    let out = renderer.render(md).expect("render");
    print!("{out}");
}
