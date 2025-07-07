use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

#[proc_macro_derive(Promptable)]
pub fn derive_promptable(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    let body = match input.data {
        Data::Struct(ref data_struct) => {
            let fields = match &data_struct.fields {
                Fields::Named(fields_named) => &fields_named.named,
                _ => unimplemented!("Only named fields are supported for Promptable"),
            };

            let prompts = fields.iter().map(|f| {
                let field_name = f.ident.as_ref().unwrap();
                let field_str = field_name.to_string();
                quote! {
                    #field_name: Promptable::prompt(&format!("{} > {}:", prompt, #field_str))
                }
            });

            quote! {
                Self {
                    #(#prompts),*
                }
            }
        }
        _ => unimplemented!("Promptable can only be derived for structs"),
    };

    quote! {
        impl Promptable for #name {
            fn prompt(prompt: &str) -> Self {
                #body
            }
        }
    }
    .into()
}
