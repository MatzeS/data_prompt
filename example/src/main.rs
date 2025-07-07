use data_prompt::Promptable;
use data_prompt_derive::Promptable;

#[derive(Promptable, Debug)]
struct Foo {
    bar: u8,
}

fn main() {
    let foo: Foo = Promptable::prompt("Input?");
    println!("Foo: {foo:?}");
}
