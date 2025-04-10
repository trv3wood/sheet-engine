use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

#[proc_macro_derive(FnCall)]
pub fn derive_fn_call(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let variants = if let syn::Data::Enum(syn::DataEnum { variants, .. }) = &input.data {
        variants
    } else {
        panic!("FnCall can only be derived for enums");
    };

    let variant_names = variants.iter().map(|v| &v.ident);

    let expanded = quote! {
        impl #name {
            pub fn new(s: &str) -> Result<Self, FormulaErr> {
                match s {
                    #(
                        stringify!(#variant_names) => Ok(Self::#variant_names),
                    )*
                    _ => Err(FormulaErr::NameError(format!("Unknown function: {}", s))),
                }
            }
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(Short)]
pub fn derive_short(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    let name = &ast.ident;
    let variants = if let syn::Data::Enum(syn::DataEnum { variants, .. }) = &ast.data {
        variants
    } else {
        panic!("Format can only be derived for enums");
    };
    let match_arms = variants.iter().map(|v| {
        let variant_name = &v.ident;
        let variant_output = &variant_name.to_string().to_uppercase().replace("ERROR", "");
        let variant_output = format!("#{}!", variant_output);
        match &v.fields {
            syn::Fields::Unit => {
                quote! { Self::#variant_name => #variant_output.to_string() }
            }
            syn::Fields::Unnamed(_) => {
                quote! { Self::#variant_name(_) => #variant_output.to_string() }
            }
            syn::Fields::Named(_) => {
                quote! { Self::#variant_name { .. } => #variant_output.to_string() }
            }
        }
    });
    let expanded = quote! {
        impl #name {
            pub fn short(&self) -> String {
                match self {
                    #(
                        #match_arms,
                    )*
                }
            }
        }
    };
    TokenStream::from(expanded)
}
