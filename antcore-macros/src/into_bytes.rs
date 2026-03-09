use proc_macro::TokenStream;
use quote::quote;
use syn::{
    DeriveInput,
    Ident,
    Result,
    parse::{Parse, ParseStream},
    parse_macro_input,
    parse_quote
};

use crate::utils::Antcore;

struct IntoBytesArgs {
    compression: bool
}

impl Parse for IntoBytesArgs {
    fn parse(input: ParseStream) -> Result<Self> {
        if !input.peek(Ident) {
            return Ok(Self { compression: true });
        }

        let ident: Ident = input.parse()?;

        match ident.to_string().as_str() {
            "compressed" => Ok(Self { compression: true }),
            "uncompressed" => Ok(Self { compression: false }),
            _ => Err(input.error("expected `uncompressed` or `compressed`"))
        }
    }
}

pub fn into_bytes(args: TokenStream, input: TokenStream) -> TokenStream {
    let parsed_args = parse_macro_input!(args as IntoBytesArgs);
    let mut item = parse_macro_input!(input as DeriveInput);

    let compression = parsed_args.compression;
    let name = &item.ident;

    item.attrs.push(parse_quote!(#[derive(
        ::rkyv::Archive,
        ::rkyv::Deserialize,
        ::rkyv::Serialize
    )]));

    quote! {
        #item

        impl #Antcore::into_bytes::IntoBytes for #name {
            const COMPRESSION: bool = #compression;
        }
    }
    .into()
}
