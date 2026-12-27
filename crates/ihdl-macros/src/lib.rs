use proc_macro::TokenStream;
use proc_macro2::{Ident, TokenStream as TokenStream2, TokenTree};
use quote::{ToTokens, format_ident, quote};
use syn::{
    Data,
    DataEnum,
    DataStruct,
    DeriveInput,
    Fields,
    GenericParam,
    Index,
    Result,
    TypeParamBound,
    WherePredicate,
    parse_quote
};

#[proc_macro_derive(CloneIn)]
pub fn derive_clone_in(input: TokenStream) -> TokenStream {
    expand(input.into())
        .unwrap_or_else(|e| e.to_compile_error().into())
        .into()
}

fn expand(input: TokenStream2) -> Result<TokenStream2> {
    let ast: DeriveInput = syn::parse2(input)?;
    let name = &ast.ident;

    let tys: Vec<_> = ast.generics.type_params().map(|p| &p.ident).collect();

    let body = match &ast.data {
        Data::Struct(s) => expand_struct(s, name, &tys),
        Data::Enum(e) => expand_enum(e, name, &tys),
        Data::Union(_) => {
            return Err(syn::Error::new_spanned(
                &ast,
                "CloneIn can only be derived for structs and enums"
            ));
        }
    };

    // Handle all generics properly
    let mut generics = ast.generics.clone();
    for p in generics.type_params_mut() {
        p.bounds.push(parse_quote!(crate::clone_in::CloneIn));
    }

    let predicates: Vec<WherePredicate> = ast
        .generics
        .type_params()
        .filter_map(|p| {
            let ty = &p.ident;
            let bounds: Vec<_> = p
                .bounds
                .iter()
                .filter(|b| matches!(b, TypeParamBound::Trait(_)))
                .collect();
            (!bounds.is_empty()).then(|| {
                parse_quote!(
                    for<'new> <#ty as crate::clone_in::CloneIn>::Cloned<'new>: #(#bounds)+*
                )
            })
        })
        .collect();
    generics.make_where_clause().predicates.extend(predicates);

    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let (_, ty_generics, _) = ast.generics.split_for_impl();

    let cloned_args = ast.generics.params.iter().map(|p| match p {
        GenericParam::Lifetime(_) => quote!('new),
        GenericParam::Type(t) => {
            let t = &t.ident;
            quote!(<#t as crate::clone_in::CloneIn>::Cloned<'new>)
        }
        GenericParam::Const(c) => c.ident.to_token_stream()
    });

    Ok(quote! {
        impl #impl_generics crate::clone_in::CloneIn for #name #ty_generics #where_clause {
            type Cloned<'new> = #name<#(#cloned_args),*>;

            fn clone_in(self, alloc: &::bumpalo::Bump) -> Self::Cloned<'_> {
                #body
            }
        }
    })
}

fn mentions(ty: TokenStream2, params: &[&Ident]) -> bool {
    ty.into_iter().any(|t| match t {
        TokenTree::Punct(p) => p.as_char() == '\'',
        TokenTree::Ident(i) => params.iter().any(|p| **p == i),
        TokenTree::Group(g) => mentions(g.stream(), params),
        TokenTree::Literal(_) => false
    })
}

fn expand_struct(input: &DataStruct, name: &Ident, params: &[&Ident]) -> TokenStream2 {
    match &input.fields {
        Fields::Named(fields) => {
            let fields = fields.named.iter().map(|f| {
                let ident = &f.ident;
                if mentions(f.ty.to_token_stream(), params) {
                    quote! { #ident: self.#ident.clone_in(alloc) }
                } else {
                    quote! { #ident: self.#ident }
                }
            });
            quote! { #name { #(#fields),* } }
        }
        Fields::Unnamed(fields) => {
            let calls = fields.unnamed.iter().enumerate().map(|(i, f)| {
                let index = Index::from(i);
                if mentions(f.ty.to_token_stream(), params) {
                    quote! { self.#index.clone_in(alloc) }
                } else {
                    quote! { self.#index }
                }
            });
            quote! { #name(#(#calls),*) }
        }
        Fields::Unit => quote! { #name }
    }
}
fn expand_enum(input: &DataEnum, name: &Ident, params: &[&Ident]) -> TokenStream2 {
    let variant_arms = input.variants.iter().map(|v| {
        let v_id = &v.ident;
        match &v.fields {
            Fields::Named(fields) => {
                let (fields, calls): (Vec<_>, Vec<_>) = fields
                    .named
                    .iter()
                    .map(|f| {
                        let ident = &f.ident;
                        if mentions(f.ty.to_token_stream(), params) {
                            (ident, quote! { #ident: #ident.clone_in(alloc) })
                        } else {
                            (ident, quote! { #ident })
                        }
                    })
                    .unzip();
                quote! { #name::#v_id{#(#fields),*} => #name::#v_id { #(#calls),* } }
            }
            Fields::Unnamed(fields) => {
                let (fields, calls): (Vec<_>, Vec<_>) = fields
                    .unnamed
                    .iter()
                    .enumerate()
                    .map(|(i, f)| {
                        let id = format_ident!("_{i}");
                        if mentions(f.ty.to_token_stream(), params) {
                            (id.clone(), quote! { #id.clone_in(alloc) })
                        } else {
                            (id.clone(), quote! { #id })
                        }
                    })
                    .unzip();
                quote! { #name::#v_id(#(#fields),*) => #name::#v_id(#(#calls),*) }
            }
            Fields::Unit => quote! { #name::#v_id => #name::#v_id }
        }
    });
    quote! {
        match self {
            #( #variant_arms ),*
        }
    }
}
