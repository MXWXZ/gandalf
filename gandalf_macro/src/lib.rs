use proc_macro::TokenStream;
use quote::quote;
use syn::{Fields, Ident, ImplItem, ItemEnum, ItemImpl, parse_macro_input, parse_quote};

/// Implement default viewer.
///
/// # Examples
/// ```ignore
/// pub struct UserViewer;
///
/// #[default_viewer]
/// impl UserViewer {}
/// ```
#[proc_macro_attribute]
pub fn default_viewer(attr: TokenStream, input: TokenStream) -> TokenStream {
    let attr = parse_macro_input!(attr as Ident);
    let mut input = parse_macro_input!(input as ItemImpl);
    let func: Vec<String> = input
        .items
        .iter()
        .map(|x| {
            if let ImplItem::Fn(x) = x {
                x.sig.ident.to_string()
            } else {
                String::new()
            }
        })
        .collect();
    let contains = |name: &str| func.iter().any(|x| x == name);
    if !contains("find") {
        input.items.push(parse_quote! {
            pub async fn find<C>(
                db: &C,
                cond: Condition,
            ) -> anyhow::Result<(Vec<#attr::Model>, u64)>
            where
                C: sea_orm::ConnectionTrait
            {
                cond.select_page(#attr::Entity::find(), db).await
            }
        });
    }
    if !contains("find_by_id") {
        input.items.push(parse_quote! {
            pub async fn find_by_id<C>(db: &C, id: &HyUuid) -> anyhow::Result<Option<#attr::Model>>
            where
                C: sea_orm::ConnectionTrait,
            {
                #attr::Entity::find_by_id(id.to_owned())
                    .one(db)
                    .await
                    .map_err(Into::into)
            }
        });
    }
    if !contains("delete_all") {
        input.items.push(parse_quote! {
            pub async fn delete_all<C>(db: &C) -> anyhow::Result<u64>
            where
                C: sea_orm::ConnectionTrait,
            {
                #attr::Entity::delete_many()
                    .exec(db)
                    .await
                    .map(|x| x.rows_affected)
                    .map_err(Into::into)
            }
        });
    }
    if !contains("delete") {
        input.items.push(parse_quote! {
            pub async fn delete<C>(db: &C, id: &[HyUuid]) -> anyhow::Result<u64>
            where
                C: sea_orm::ConnectionTrait,
            {
                #attr::Entity::delete_many()
                    .filter(#attr::Column::Id.is_in(uuids2strings(id)))
                    .exec(db)
                    .await
                    .map(|x| x.rows_affected)
                    .map_err(Into::into)
            }
        });
    }
    if !contains("count") {
        input.items.push(parse_quote! {
            pub async fn count<C>(
                db: &C,
                cond: Condition,
            ) -> anyhow::Result<u64>
            where
                C: sea_orm::ConnectionTrait,
            {
                Ok(cond.build(#attr::Entity::find()).0.count(db).await?)
            }
        });
    }

    quote! {
        #input
    }
    .into()
}

#[proc_macro_derive(EnumName)]
pub fn derive_enum_name(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as ItemEnum);
    let enum_name = &input.ident;
    let vis = &input.vis;

    let match_arms: Vec<_> = input
        .variants
        .iter()
        .map(|v| {
            let name = &v.ident;
            let snake_name = to_snake(&name.to_string());
            let pattern = match &v.fields {
                Fields::Unnamed(_) => quote! { #enum_name::#name(_) },
                Fields::Unit => quote! { #enum_name::#name },
                _ => panic!("Not supported field"),
            };
            quote! { #pattern => #snake_name, }
        })
        .collect();

    quote! {
        impl #enum_name {
            #vis fn snake_name(&self) -> &'static str {
                match self {
                    #(#match_arms)*
                }
            }
        }
    }
    .into()
}

fn to_snake(s: &str) -> String {
    let mut snake = String::new();

    for c in s.chars() {
        if c.is_uppercase() {
            if !snake.is_empty() && !snake.ends_with('_') {
                snake.push('_');
            }
            snake.extend(c.to_lowercase());
        } else {
            snake.push(c);
        }
    }

    snake
}

#[proc_macro_attribute]
pub fn default_column(_: TokenStream, input: TokenStream) -> TokenStream {
    let entity = syn::parse_macro_input!(input as syn::ItemStruct);

    quote! {
        #entity

        impl DefaultColumnTrait for Column {
            fn get_created_at() -> impl ColumnTrait {
                Self::CreatedAt
            }

            fn get_updated_at() -> impl ColumnTrait {
                Self::UpdatedAt
            }
        }
    }
    .into()
}
