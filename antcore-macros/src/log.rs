use std::sync::LazyLock;

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::{
    LitStr,
    Result,
    Token,
    parse::{Parse, ParseStream},
    parse_macro_input
};

use crate::utils::Antcore;

static LOG_LEVEL: LazyLock<LogLevel> = LazyLock::new(|| {
    option_env!("LOG_LEVEL").map_or(LogLevel::Info, |level| {
        match level.to_lowercase().as_str() {
            "error" | "0" => LogLevel::Error,
            "warn" | "1" => LogLevel::Warn,
            "info" | "2" => LogLevel::Info,
            "debug" | "3" => LogLevel::Debug,
            "trace" | "4" => LogLevel::Trace,
            _ => {
                println!("Invalid LOG_LEVEL: {level}, defaulting to Info");
                LogLevel::Info
            }
        }
    })
});

pub struct LogInput {
    base: LitStr,
    rest: TokenStream2
}

#[expect(clippy::arbitrary_source_item_ordering, reason = "ordered by index")]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace
}

impl Parse for LogInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let base = input.parse()?;

        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }

        let rest = input.parse()?;

        Ok(Self { base, rest })
    }
}

impl ToTokens for LogLevel {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self {
            Self::Error => tokens.extend(quote! { "ERROR" }),
            Self::Warn => tokens.extend(quote! { "WARN " }),
            Self::Info => tokens.extend(quote! { "INFO " }),
            Self::Debug => tokens.extend(quote! { "DEBUG" }),
            Self::Trace => tokens.extend(quote! { "TRACE" })
        }
    }
}


pub fn log(level: LogLevel, tokens: TokenStream) -> TokenStream {
    let LogInput { base, rest } = parse_macro_input!(tokens as LogInput);

    if level > *LOG_LEVEL {
        return TokenStream::new();
    }

    // TODO this creates a span offset and i'm not awake enough to figure it out
    let format = LitStr::new(
        &{
            let mut format = String::from("{} ");

            format.push_str(&base.value());

            format
        },
        base.span()
    );

    quote! {
        println!(
            #format,
            #Antcore::log::log_base(#level),
            #rest
        )
    }
    .into()
}
