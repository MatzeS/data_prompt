use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

#[proc_macro_derive(Promptable)]
pub fn derive_promptable(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    let field_names = match input.data {
        Data::Struct(ref data_struct) => {
            let fields = match &data_struct.fields {
                Fields::Named(fields_named) => &fields_named.named,
                _ => unimplemented!("Only named fields are supported for Promptable"),
            };

            fields
                .iter()
                .map(|f| f.ident.clone().unwrap())
                .collect::<Vec<_>>()
        }
        _ => unimplemented!("Promptable can only be derived for structs"),
    };

    let field_names_str = field_names
        .clone()
        .into_iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>();

    quote! {
        impl Promptable for #name {
            fn prompt(prompt: &str) -> Self {
                Self {
                    #( #field_names: Promptable::prompt(&format!("{} > {}:", prompt, #field_names_str)) ),*
                }
            }

            fn edit(&mut self, prompt: &str) {
                loop {
                    let options: Vec<&str> = vec![
                        #( #field_names_str, )*
                        "> Confirm"
                    ];

                    let answer = data_prompt::inquire::Select::new("How to proceed?", options).prompt().unwrap();

                    match answer {
                        #( #field_names_str => self. #field_names .edit(format!("{} > {}:", prompt, #field_names_str).as_str()), )*
                        "> Confirm" => break,
                        _ => panic!("invalid branch")
                    }
                }
            }
        }
    }
    .into()
}
