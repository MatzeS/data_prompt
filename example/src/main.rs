use data_prompt::Promptable;
use data_prompt_derive::Promptable;

#[derive(Promptable, Debug, Default)]
struct Foo {
    bar: u8,
    foo: String,
}

fn main() {
    let mut foo: Foo = Foo::default();
    foo.edit("Input?");
    println!("Foo: {foo:?}");
}
