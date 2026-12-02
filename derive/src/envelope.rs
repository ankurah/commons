//! Envelope serialization for a minted Ankurah component. Identity is supplied by
//! the Component derive's validated descriptor, including each property's entity ID.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{punctuated::Punctuated, spanned::Spanned, Data, DeriveInput, Fields, Meta, Token};

pub fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(&input.generics, "an envelope component takes no type or lifetime parameters"));
    }
    let name = &input.ident;
    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => return Err(syn::Error::new_spanned(input, "an envelope component is a struct with named fields")),
        },
        _ => return Err(syn::Error::new_spanned(input, "an envelope component is a struct")),
    };
    let mut minted = false;
    let mut must_understand = false;
    for attr in &input.attrs {
        if attr.path().is_ident("component") {
            for meta in attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)? {
                if meta.path().is_ident("system") {
                    return Err(syn::Error::new_spanned(meta, "a built-in component has no entity ID and cannot travel in an envelope"));
                }
                minted |= meta.path().is_ident("mint");
            }
        } else if attr.path().is_ident("envelope") {
            attr.parse_nested_meta(|meta| {
                if !meta.path.is_ident("must_understand") || (!meta.input.is_empty() && !meta.input.peek(Token![,])) {
                    return Err(meta.error("an envelope component takes only the bare flag `must_understand`"));
                }
                if std::mem::replace(&mut must_understand, true) {
                    return Err(meta.error("must_understand is declared twice"));
                }
                Ok(())
            })?;
        }
    }
    if !minted {
        return Err(syn::Error::new_spanned(
            name,
            "an envelope component requires #[component(mint = \"file.evpack\")]; its component and property IDs come from that mint",
        ));
    }
    let private = quote!(::ankurah_commons::envelope::__private);
    let mut writes = Vec::new();
    let mut reads = Vec::new();
    let mut checks = Vec::new();
    for field in fields {
        let ident = field.ident.as_ref().expect("named fields were checked");
        let ty = &field.ty;
        let mut ephemeral = false;
        for attr in &field.attrs {
            if attr.path().is_ident("envelope") {
                return Err(syn::Error::new_spanned(
                    attr,
                    "properties use their minted entity IDs; no field-level envelope attribute is needed",
                ));
            }
            if attr.path().is_ident("component") {
                ephemeral |= attr
                    .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?
                    .iter()
                    .any(|meta| matches!(meta, Meta::Path(path) if path.is_ident("ephemeral")));
            }
        }
        if ephemeral {
            reads.push(quote!(#ident: ::core::default::Default::default()));
        } else {
            let field_name = ident.to_string();
            let property_id = quote!(#private::property_id::<Self>(#field_name));
            writes.push(quote!(properties.write(#property_id, &self.#ident)?;));
            reads.push(quote!(#ident: properties.read::<#ty>(#property_id)?));
            checks.push(quote_spanned!(ty.span()=>
                const _: () = #private::check_value_type(<#ty as #private::Property>::VALUE_TYPE);
            ));
        }
    }
    Ok(quote! {
        impl ::ankurah_commons::envelope::EnvelopeComponent for #name {
            fn id() -> #private::EntityId { #private::component_id::<Self>() }
            const MUST_UNDERSTAND: bool = #must_understand;
            #[allow(unused_variables)]
            fn write_properties(&self, properties: &mut ::ankurah_commons::envelope::PropertyWriter)
                -> ::core::result::Result<(), ::ankurah_commons::envelope::EncodeError> {
                #(#writes)*
                ::core::result::Result::Ok(())
            }
            #[allow(unused_variables)]
            fn read_properties(properties: &::ankurah_commons::envelope::PropertyReader<'_>)
                -> ::core::result::Result<Self, ::ankurah_commons::envelope::ReadError> {
                ::core::result::Result::Ok(Self { #(#reads),* })
            }
        }
        #(#checks)*
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn requires_minted_identity_and_rejects_permanent_field_numbers() {
        let missing = expand(&parse_quote!(
            struct Label {
                text: String,
            }
        ))
        .unwrap_err();
        assert!(missing.to_string().contains("requires #[component(mint"));
        let numbered = expand(&parse_quote!(
            #[component(mint = "label.evpack")]
            struct Label {
                #[envelope(number = 0)]
                text: String,
            }
        ))
        .unwrap_err();
        assert!(numbered.to_string().contains("minted entity IDs"));
    }

    #[test]
    fn rejects_builtin_components_and_invalid_flags() {
        assert!(expand(&parse_quote!(
            #[component(system = "Model", mint = "x.evpack")]
            struct X {}
        ))
        .is_err());
        assert!(expand(&parse_quote!(
            #[component(mint = "x.evpack")]
            #[envelope(must_understand = true)]
            struct X {}
        ))
        .is_err());
        assert!(expand(&parse_quote!(
            #[component(mint = "x.evpack")]
            #[envelope(must_understand, must_understand)]
            struct X {}
        ))
        .is_err());
    }

    #[test]
    fn ephemeral_fields_do_not_become_envelope_properties() {
        let expansion = expand(&parse_quote!(
            #[component(mint = "label.evpack")]
            struct Label {
                text: String,
                #[component(ephemeral)]
                cache: usize,
            }
        ))
        .unwrap()
        .to_string();
        assert!(expansion.contains("property_id :: < Self > (\"text\")"));
        assert!(!expansion.contains("property_id :: < Self > (\"cache\")"));
        assert!(expansion.contains("cache : :: core :: default :: Default :: default"));
    }
}
