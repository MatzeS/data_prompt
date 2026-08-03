#[doc(hidden)]
pub extern crate inquire;

use std::fmt::Display;

pub use data_prompt_derive::Promptable;

pub trait Promptable {
    fn prompt(prompt: &str) -> Self;
    fn edit(&mut self, prompt: &str);
}

impl<T: Promptable> Promptable for Option<T> {
    fn prompt(prompt: &str) -> Self {
        let set = bool::prompt(format!("{prompt} Set value?").as_str());
        match set {
            true => Some(T::prompt("Value?")),
            false => None,
        }
    }

    fn edit(&mut self, prompt: &str) {
        match self {
            Some(inner) => {
                let options: Vec<&str> = vec!["Edit", "Delete", "Confirm"];

                let answer = inquire::Select::new("How to proceed?", options)
                    .prompt()
                    .unwrap();

                match answer {
                    "Edit" => {
                        inner.edit(prompt);
                    }
                    "Delete" => *self = None,
                    "Confirm" => {}
                    _ => unreachable!(),
                }
            }
            None => {
                let options: Vec<&str> = vec!["Create", "Confirm"];

                let answer = inquire::Select::new("How to proceed?", options)
                    .prompt()
                    .unwrap();

                match answer {
                    "Create" => {
                        *self = Some(T::prompt(prompt));
                    }
                    "Confirm" => {}
                    _ => unreachable!(),
                }
            }
        }
    }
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

#[cfg(feature = "chrono")]
impl Promptable for chrono::NaiveDate {
    fn prompt(prompt: &str) -> Self {
        use chrono::NaiveDate;

        inquire::DateSelect::new(prompt)
            .with_starting_date(NaiveDate::from_ymd_opt(2000, 1, 1).unwrap())
            .with_week_start(chrono::Weekday::Mon) //TODO localization configurable?
            .prompt()
            .unwrap()
    }

    fn edit(&mut self, prompt: &str) {
        use chrono::NaiveDate;

        *self = inquire::DateSelect::new(prompt)
            .with_starting_date(NaiveDate::from_ymd_opt(2000, 1, 1).unwrap())
            .with_week_start(chrono::Weekday::Mon) //TODO localization configurable?
            .with_default(*self)
            .prompt()
            .unwrap();
    }
}

#[derive(Clone)]
pub struct IndexedOption<T: Display> {
    pub index: usize,
    pub option: T,
}

impl<T: Display> Display for IndexedOption<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{}", self.option)
    }
}

impl<T> Promptable for &mut [T]
where
    T: Promptable + Display,
{
    fn prompt(_prompt: &str) -> Self {
        panic!("not possible");
    }

    fn edit(&mut self, prompt: &str) {
        println!("{prompt}");
        loop {
            let options: Vec<_> = self
                .iter()
                .enumerate()
                .map(|(index, option)| IndexedOption {
                    index,
                    option: option.to_string(),
                })
                .collect();
            let choice = inquire::Select::new("Select entry:", options.clone())
                .prompt_skippable()
                .unwrap();

            match choice {
                Some(IndexedOption { index, option: _ }) => self.get_mut(index).unwrap().edit(""),
                None => return,
            }
        }
    }
}
