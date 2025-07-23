#[doc(hidden)]
pub extern crate inquire;

pub use data_prompt_derive::Promptable;

pub trait Promptable {
    fn prompt(prompt: &str) -> Self;
    fn edit(&mut self, prompt: &str);
}

impl Promptable for bool {
    fn prompt(prompt: &str) -> Self {
        inquire::Select::new(prompt, vec![true, false])
            .with_formatter(&|e| match *e.value {
                true => "Yes".to_string(),
                false => "No".to_string(),
            })
            .prompt()
            .unwrap() // TODO unwrap
    }

    fn edit(&mut self, prompt: &str) {
        let options = vec![true, false];
        *self = inquire::Select::new(prompt, options.clone())
            .with_formatter(&|e| match *e.value {
                true => "Yes".to_string(),
                false => "No".to_string(),
            })
            .with_starting_cursor(options.iter().position(|e| *e == *self).unwrap())
            .prompt()
            .unwrap(); // TODO unwrap    
    }
}

macro_rules! promptable_primitive {
    ($ty:tt) => {
        impl Promptable for $ty {
            fn prompt(prompt: &str) -> Self {
                inquire::CustomType::new(prompt).prompt().unwrap() // TODO unwrap
            }

            fn edit(&mut self, prompt: &str) {
                *self = inquire::CustomType::<$ty>::new(prompt)
                    .with_starting_input(format!("{}", *self).as_str())
                    .prompt()
                    .unwrap(); // TODO unwrap
            }
        }
    };
}

promptable_primitive!(u8);
promptable_primitive!(u16);
promptable_primitive!(u32);
promptable_primitive!(u64);
promptable_primitive!(i8);
promptable_primitive!(i16);
promptable_primitive!(i32);
promptable_primitive!(i64);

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
