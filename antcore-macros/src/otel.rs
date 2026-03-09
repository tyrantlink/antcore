use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::{
    Expr,
    Ident,
    Result,
    Token,
    parse::{Parse, ParseStream},
    parse_macro_input
};

use crate::utils::{Antcore, option_to_tokens};

struct TraceInput {
    block:   TokenStream2,
    context: Option<Expr>,
    name:    Expr
}

impl Parse for TraceInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let name = input.parse()?;
        let mut context = None;
        input.parse::<Token![,]>()?;

        if input.peek(Ident) && input.peek2(Token![=]) {
            let name = input.parse::<Ident>()?;

            if name.to_string().as_str() != "context" {
                return Err(input.error(format!("unknown argument: {name}")));
            }

            input.parse::<Token![=]>()?;
            context = Some(input.parse()?);
            input.parse::<Token![,]>()?;
        }

        Ok(Self {
            block: input.parse()?,
            context,
            name
        })
    }
}

impl ToTokens for TraceInput {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let name = &self.name;
        let block = &self.block;
        let context = option_to_tokens(self.context.as_ref());

        tokens.extend(quote! {
            #Antcore::otel::_trace(
                #name,
                |_context| {
                    #Antcore::otel::FutureExt::with_context(
                        async #block,
                        _context
                    )
                },
                #context
            )
        });
    }
}

pub fn trace(input: TokenStream) -> TokenStream {
    let trace_input = parse_macro_input!(input as TraceInput);

    quote! { #trace_input }.into()
}
