use std::collections::{BTreeMap, BTreeSet};

use darling::{FromDeriveInput, FromMeta, FromVariant};
use quote::quote;
use syn::{DeriveInput, Generics, Ident, parse_macro_input, spanned::Spanned};

#[derive(Debug, FromMeta)]
struct RmEnumAttr {
    from: Ident,
    #[darling(default)]
    all: Vec<Ident>,
}

#[derive(Debug, FromMeta)]
struct RmVariantAttr {
    #[darling(default)]
    from: Vec<Ident>,
}

#[derive(Debug, FromVariant)]
#[darling(attributes(reverse_map))]
struct RmVariant {
    ident: Ident,
    #[darling(flatten)]
    attr: RmVariantAttr,
}

#[derive(Debug)]
struct RmVariants {
    variants: Vec<RmVariant>,
}

#[derive(Debug, FromDeriveInput)]
#[darling(attributes(reverse_map))]
struct RmEnum {
    ident: Ident,
    generics: Generics,
    data: RmVariants,
    #[darling(flatten)]
    attr: RmEnumAttr,
}

impl TryFrom<&syn::Data> for RmVariants {
    type Error = darling::Error;

    fn try_from(data: &syn::Data) -> Result<Self, Self::Error> {
        let mut errors = darling::Error::accumulator();
        let syn::Data::Enum(variants) = data else {
            Err(syn::Error::new(
                match data {
                    syn::Data::Struct(data) => data.struct_token.span(),
                    syn::Data::Union(data) => data.union_token.span(),
                    _ => unreachable!(),
                },
                "expected `enum`",
            ))?
        };
        let variants = variants
            .variants
            .iter()
            .filter_map(|variant| errors.handle(RmVariant::from_variant(variant)))
            .collect();
        errors.finish()?;
        Ok(Self { variants })
    }
}

#[proc_macro_derive(ReverseMap, attributes(reverse_map))]
pub fn derive_reverse_map(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let output = try_derive(input).unwrap_or_else(syn::Error::into_compile_error);
    output.into()
}

fn try_derive(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let RmEnum {
        ident,
        generics,
        data,
        attr: RmEnumAttr {
            from: from_enum,
            all,
        },
    } = RmEnum::from_derive_input(&input)?;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let mut reverse_map = BTreeMap::<_, BTreeSet<_>>::new();
    let mut direct_map = BTreeMap::<_, BTreeSet<_>>::new();
    for RmVariant {
        ident,
        attr: RmVariantAttr { mut from },
    } in data.variants
    {
        from.append(&mut all.clone());
        for from in from {
            reverse_map
                .entry(from.clone())
                .or_default()
                .insert(ident.clone());
            direct_map.entry(ident.clone()).or_default().insert(from);
        }
    }
    let reverse_arms = reverse_map.into_iter().map(|(from, to)| {
        let to = to.into_iter().map(|to| quote! { #ident::#to });
        quote! { Self::#from => &[#(#to,)*], }
    });
    let direct_arms = direct_map.into_iter().map(|(to, from)| {
        let from = from.into_iter().map(|from| quote! { #from_enum::#from });
        quote! { Self::#to => &[#(#from,)*], }
    });
    let output = quote! {
        impl #impl_generics ::core::convert::AsRef<[#ident #ty_generics]> for #from_enum #where_clause {
            fn as_ref(&self) -> &[#ident #ty_generics] {
                match self {
                    #(#reverse_arms)*
                    #[allow(unreachable)]
                    _ => &[],
                }
            }
        }

        impl #impl_generics ::core::convert::AsRef<[#from_enum]> for #ident #ty_generics #where_clause {
            fn as_ref(&self) -> &[#from_enum] {
                match self {
                    #(#direct_arms)*
                    #[allow(unreachable)]
                    _ => &[],
                }
            }
        }
    };
    Ok(output)
}
