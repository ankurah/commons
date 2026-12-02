use proc_macro::TokenStream;

mod envelope;

#[proc_macro_derive(EnvelopeComponent, attributes(envelope))]
pub fn envelope_component(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    envelope::expand(&input).unwrap_or_else(syn::Error::into_compile_error).into()
}
