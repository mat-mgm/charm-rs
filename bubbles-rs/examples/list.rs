//! Filterable list. Press 'q' or ctrl+c to quit, '/' to filter.

use bubbles_rs::list::{DefaultDelegate, Item, Model};
use bubbletea_rs as tea;

struct Fruit {
    name: String,
    desc: String,
}

impl Fruit {
    fn new(name: &str, desc: &str) -> Box<dyn Item> {
        Box::new(Self { name: name.into(), desc: desc.into() })
    }
}

impl Item for Fruit {
    fn filter_value(&self) -> &str { &self.name }
    fn title(&self) -> Option<&str> { Some(&self.name) }
    fn description(&self) -> Option<&str> { Some(&self.desc) }
}

struct App {
    list: Model,
}

impl tea::Model for App {
    fn init(&mut self) -> Option<tea::Cmd> { None }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            if kp.to_string() == "ctrl+c" {
                return Some(tea::quit());
            }
        }
        self.list.update(&msg)
    }

    fn view(&self) -> tea::View {
        tea::View::new(self.list.view())
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    let items = vec![
        Fruit::new("Apple",      "Crisp and sweet"),
        Fruit::new("Banana",     "Soft and creamy"),
        Fruit::new("Cherry",     "Tart and juicy"),
        Fruit::new("Durian",     "Distinctive aroma"),
        Fruit::new("Elderberry", "Dark and tangy"),
        Fruit::new("Fig",        "Soft and jammy"),
        Fruit::new("Guava",      "Tropical sweetness"),
    ];
    let mut m = Model::new(items, Box::new(DefaultDelegate::new()), 40, 20);
    m.title = "Fruits".into();
    tea::Program::new(App { list: m }).run().await?;
    Ok(())
}
