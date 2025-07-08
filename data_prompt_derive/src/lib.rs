use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

#[proc_macro_derive(Promptable)]
pub fn derive_promptable(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    match input.data {
        Data::Struct(ref data_struct) => {
            let fields = match &data_struct.fields {
                Fields::Named(fields_named) => &fields_named.named,
                _ => unimplemented!("Only named fields are supported for Promptable"),
            };

            let field_names = fields
                .iter()
                .map(|f| f.ident.clone().unwrap())
                .collect::<Vec<_>>();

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
        Data::Enum(ref data_enum) => {
            let variants = data_enum
                .variants
                .iter()
                .map(|e| e.ident.clone())
                .collect::<Vec<_>>();

            let variant_names = variants.iter().map(|e| e.to_string()).collect::<Vec<_>>();
            // TODO all variants are unitary

            quote! {
                impl Promptable for #name {
                    fn prompt(prompt: &str) -> Self {
                        let options: Vec<&str> = vec![
                            #( #variant_names, )*
                        ];

                        let answer = data_prompt::inquire::Select::new("Which variant?", options).prompt().unwrap();

                        match answer {
                            #( #variant_names => Self:: #variants, )*
                            _ => panic!("invalid branch")
                        }
                    }

                    fn edit(&mut self, prompt: &str) {
                        *self = Self::prompt(prompt);
                    }
                }
            }
            .into()
        }
        Data::Union(_) => {
            unimplemented!("Promptable not implemented for unions")
        }
    }
}
