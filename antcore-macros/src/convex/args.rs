use proc_macro::TokenStream as TokenStream1;
use proc_macro2::{TokenStream as TokenStream2, TokenTree};
use quote::quote;
use syn::{
    Expr,
    LitStr,
    Result,
    Token,
    parse::{Parse, ParseStream},
    parse_macro_input
};

use crate::utils::Antcore;

enum ConvexEntry {
    KeyValue {
        key:   LitStr,
        value: Expr
    },
    Spread(Expr),
    Tuple(Expr)
}

impl Parse for ConvexEntry {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(Token![*]) {
            input.parse::<Token![*]>()?;
            Ok(Self::Spread(input.parse()?))
            // ? for some super stupid reason
            // ? ident peek excludes keywords
            // ? (it's probably not a stupid reason but it's a pain)
            // ? so we have to peek the old fashioned way
        } else if let Some((key, ..)) = input.cursor().ident() &&
            input.peek2(Token![:])
        {
            input.parse::<TokenTree>()?;
            input.parse::<Token![:]>()?;
            let value = input.parse()?;
            Ok(Self::KeyValue {
                key: LitStr::new(&key.to_string(), key.span()),
                value
            })
        } else {
            Ok(Self::Tuple(input.parse()?))
        }
    }
}

struct ConvexArgsInput {
    entries:        Vec<TokenStream2>,
    spread_entries: Vec<TokenStream2>
}

impl Parse for ConvexArgsInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut entries = Vec::new();
        let mut spread_entries = Vec::new();

        for entry in input.parse_terminated(ConvexEntry::parse, Token![,])? {
            match entry {
                ConvexEntry::KeyValue { key, value } => {
                    entries.push(quote! {(
                        #key.to_owned(),
                        #Antcore::convex::BetterConvexValue::from(
                            #value
                        )
                        .into()
                    )});
                }
                ConvexEntry::Tuple(expr) => {
                    entries.push(quote! { #expr });
                }
                ConvexEntry::Spread(expr) => {
                    spread_entries.push(quote! { #expr });
                }
            }
        }

        Ok(Self {
            entries,
            spread_entries
        })
    }
}

pub fn convex_args(input: TokenStream1) -> TokenStream1 {
    let ConvexArgsInput {
        entries,
        spread_entries
    } = parse_macro_input!(input as ConvexArgsInput);

    let base = quote! {
        ::std::collections::BTreeMap::<
            String,
            #Antcore::convex::Value
        >::from_iter(
            [#(#entries),*]
        )
    };

    if spread_entries.is_empty() {
        base.into()
    } else {
        quote! {{
            let mut map = #base;
            #(map.extend(#spread_entries);)*
            map
        }}
        .into()
    }
}
