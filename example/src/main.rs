use data_prompt::Promptable;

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
