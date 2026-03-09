use proc_macro::TokenStream;
use quote::quote;
use syn::{Ident, parse_macro_input};

use crate::utils::Antcore;


pub fn convex_id(input: TokenStream) -> TokenStream {
    let name = parse_macro_input!(input as Ident);

    quote! {
        #[derive(
            Debug,
            Clone,
            Default,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Hash,
            serde::Serialize,
            serde::Deserialize,
            rkyv::Archive,
            rkyv::Deserialize,
            rkyv::Serialize,
        )]
        #[repr(transparent)]
        pub struct #name(pub ::std::sync::Arc<str>);

        impl ::std::ops::Deref for #name {
            type Target = str;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl ::std::str::FromStr for #name {
            type Err = anyhow::Error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                #Antcore::convex::validate_convex_id(s)?;
                Ok(Self(s.into()))
            }
        }

        impl ::std::fmt::Display for #name {
            fn fmt(
                &self,
                f: &mut ::std::fmt::Formatter<'_>
            ) -> Result<(), ::std::fmt::Error> {
                write!(f, "{}", self.0)
            }
        }

        impl #name {
            pub fn new(id: String) -> Result<Self, anyhow::Error> {
                #Antcore::convex::validate_convex_id(&id)?;
                Ok(Self(::std::sync::Arc::from(id)))
            }

            pub fn new_unchecked(id: String) -> Self {
                Self(::std::sync::Arc::from(id))
            }

            pub fn validate(&self) -> Result<(), anyhow::Error> {
                #Antcore::convex::validate_convex_id(&self.0)
            }
        }
    }
    .into()
}
