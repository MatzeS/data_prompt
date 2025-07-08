#[doc(hidden)]
pub extern crate inquire;

pub use data_prompt_derive::Promptable;

pub trait Promptable {
    fn prompt(prompt: &str) -> Self;
    fn edit(&mut self, prompt: &str);
}

impl Promptable for u8 {
    fn prompt(prompt: &str) -> Self {
        inquire::CustomType::new(prompt).prompt().unwrap() // TODO unwrap
    }

    fn edit(&mut self, prompt: &str) {
        *self = inquire::CustomType::<u8>::new(prompt)
            .with_starting_input(format!("{}", *self).as_str())
            .prompt()
            .unwrap(); // TODO unwrap    
    }
}

impl Promptable for String {
    fn prompt(prompt: &str) -> Self {
        inquire::Text::new(prompt).prompt().unwrap() // TODO unwrap
    }

    fn edit(&mut self, prompt: &str) {
        *self = inquire::Text::new(prompt)
            .with_initial_value(self.as_str())
            .prompt()
            .unwrap(); // TODO unwrap
    }
}
