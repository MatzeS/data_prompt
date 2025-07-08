use data_prompt::Promptable;
use data_prompt_derive::Promptable;

#[derive(Promptable, Default, Debug)]
enum Bar {
    #[default]
    A,
    B,
    C,
}

#[derive(Promptable, Debug, Default)]
struct Foo {
    bar: Bar,
    foo: String,
}

fn main() {
    let mut foo: Foo = Foo::default();
    foo.edit("Input?");
    println!("Foo: {foo:?}");
}
