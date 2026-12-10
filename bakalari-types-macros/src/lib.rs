use proc_macro::TokenStream;
//use proc_macro2::Span;
use quote::{ToTokens, quote};
use syn::{
    ExprStruct, Ident, LitBool, Type, parse::{Parse, ParseStream}, parse_macro_input,
};

#[proc_macro]
pub fn new_endpoint(input: TokenStream) -> TokenStream {
    let Endpoint {
        name,
        method,
        url,
        auth,
        content_type,
        response,
        request,
        open_api,
    } = parse_macro_input!(input as Endpoint);

    let endpoind_def = match method {
        Method::Get => quote! {
            crate::endpoints::TEndpoint::Get {
                url: #url,
                auth: #auth,
                _types: std::marker::PhantomData,
        };
        },
        Method::Post => quote! {
            crate::endpoints::TEndpoint::Post {
                url: #url,
                auth: #auth,
                content_type: #content_type,
                _types: std::marker::PhantomData,
        };
        },
        Method::Put => quote! {
            crate::endpoints::TEndpoint::Put {
                url: #url,
                auth: #auth,
                content_type: #content_type,
                _types: std::marker::PhantomData,
        };
        },
    };

    //let const_name = Ident::new(
    //     format!(
    //         "{}_{}_ENDPOINT",
    //         method.to_string().to_uppercase(),
    //         name.to_string().to_uppercase()
    //     )
    //     .as_str(),
    //     Span::call_site(),
    // );

    let open_api = match open_api.value() {
        true => {
            let open_api_auth = if auth.value() {
                quote! { security(("bearerAuth" = [])), }
            } else {
                quote! {}
            };

            let http_content_type = match content_type {
                ContentType::Urlencoded => "application/x-www-form-urlencoded",
                ContentType::Json => "application/json",
            };
            quote! {
                #[utoipa::path(
                    post,
                    path = #url,
                    // tag = "TAG",
                    #open_api_auth
                    params(
                        // (
                        //     "atomId" = String,
                        //     description = "Atom Id",
                        //     Path
                        // ) //TODO + url parsing
                    ),
                    request_body(
                        content = #request,
                        content_type = #http_content_type
                    ),
                    responses(
                        (
                            status = 200,
                            description = "success",
                            body = #response
                        )
                    )
                )
                ]
                fn #name() {}

                #[derive(utoipa::OpenApi)]
                #[openapi(paths(
                    #name
                ))]
                pub(crate) struct OpenAPI{
                }
            }
        }
        false => {
            quote! {}
        }
    };
    quote! {
        pub mod #name{
            pub const ENDPOINT: crate::endpoints::TEndpoint<#response, #request> =
                #endpoind_def
            pub type Response = #response;
            pub type Request = #request;

            #open_api
        }
    }
    .into()
}

struct Endpoint {
    name: Ident,
    method: Method,
    url: ExprStruct,
    auth: LitBool,
    content_type: ContentType,
    response: Type,
    request: Type,
    open_api: LitBool,
}

impl Parse for Endpoint {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name = input.parse()?;

        input.parse::<syn::Token![,]>()?;
        let method: Method = input.parse::<Ident>()?.to_string().into();

        input.parse::<syn::Token![,]>()?;
        let url = input.parse()?;

        input.parse::<syn::Token![,]>()?;
        let auth = input.parse()?;

        let content_type;
        match method {
            Method::Get => {
                content_type = ContentType::Json;
            }
            Method::Post => {
                input.parse::<syn::Token![,]>()?;
                content_type = input.parse::<Ident>()?.to_string().into();
            }
            Method::Put => {
                input.parse::<syn::Token![,]>()?;
                content_type = input.parse::<Ident>()?.to_string().into();
            }
        }

        input.parse::<syn::Token![,]>()?;
        let response = input.parse()?;

        let request: Type;
        match method {
            Method::Get => {
                request = syn::parse_str("()")?;
            }
            Method::Post => {
                input.parse::<syn::Token![,]>()?;
                request = input.parse()?;
            }
            Method::Put => {
                input.parse::<syn::Token![,]>()?;
                request = input.parse()?;
            }
        }

        input.parse::<syn::Token![,]>()?;
        let open_api = input.parse()?;

        Ok(Self {
            name,
            method,
            url,
            auth,
            content_type,
            response,
            request,
            open_api,
        })
    }
}

enum ContentType {
    Urlencoded,
    Json,
}

impl From<String> for ContentType {
    fn from(value: String) -> Self {
        match value.to_lowercase().as_str() {
            "json" => ContentType::Json,
            "urlencoded" => ContentType::Urlencoded,
            _ => panic!("Err; TODO \"{}\"", value),
        }
    }
}

impl ToTokens for ContentType {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        match self {
            ContentType::Urlencoded => tokens.extend(quote! {crate::endpoints::ContentType::Json}),
            ContentType::Json => tokens.extend(quote! {crate::endpoints::ContentType::Json}),
        }
    }
}

enum Method {
    Get,
    Post,
    Put,
}

impl From<String> for Method {
    fn from(value: String) -> Self {
        match value.to_lowercase().as_str() {
            "get" => Method::Get,
            "post" => Method::Post,
            "put" => Method::Put,
            _ => panic!("Err; TODO \"{}\"", value),
        }
    }
}

// impl Method {
//     pub fn to_string(self) -> String {
//         match self {
//             Method::Get => "Get".to_string(),
//             Method::Post => "Post".to_string(),
//             Method::Put => "Put".to_string(),
//         }
//     }
// }
