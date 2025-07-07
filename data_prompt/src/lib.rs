pub trait Promptable {
    fn prompt(prompt: &str) -> Self;
}

impl Promptable for u8 {
    fn prompt(prompt: &str) -> Self {
        inquire::CustomType::new(prompt).prompt().unwrap() // TODO unwrap
    }
}

impl Promptable for String {
    fn prompt(prompt: &str) -> Self {
        inquire::Text::new(prompt).prompt().unwrap() // TODO unwrap
    }
}
