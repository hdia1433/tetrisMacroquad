#![allow(non_snake_case)]

use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, Ident};

#[proc_macro_derive(Scene)]
pub fn sceneDerive(items: TokenStream) -> TokenStream
{
    let ast: DeriveInput = syn::parse_macro_input!(items as DeriveInput);
    let ident: Ident = ast.ident;

    quote! 
    {
        impl Scene for #ident
        {

        }
    }.into()
}