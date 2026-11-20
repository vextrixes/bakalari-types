use std::marker::PhantomData;
pub enum Endpoint<Response, Request> {
    //TODO: better url handling. (defining api version/is base url used/query/url params)
    Get {
        url: &'static str,
        auth: bool,
        _types: PhantomData<fn() -> (Response, Request)>,
    },
    Post {
        url: &'static str,
        auth: bool,
        content_type: ContentType,
        _types: PhantomData<fn() -> (Response, Request)>,
    },
    Put {
        url: &'static str,
        auth: bool,
        content_type: ContentType,
        _types: PhantomData<fn() -> (Response, Request)>,
    },
}

pub enum ContentType {
    Urlencoded,
    Json,
}

pub(crate) mod macros {
    macro_rules! new_endpoint {
        ($name:ident, Get, $url:literal, $auth:literal, $response:ty) => {
            pub const $name: crate::endpoints::Endpoint<$response, ()> =
                crate::endpoints::Endpoint::Get {
                    url: $url,
                    auth: $auth,
                    _types: PhantomData,
                };
        };
        ($name:ident, Post, $url:literal, $auth:literal, $content_type:path, $response:ty, $request:ty) => {
            pub const $name: crate::endpoints::Endpoint<$response, $request> =
                crate::endpoints::Endpoint::Post {
                    url: $url,
                    auth: $auth,
                    content_type: $content_type,
                    _types: PhantomData,
                };
        };
        ($name:ident, Post, $url:literal, $auth:literal, $response:ty, $request:ty) => {
            pub const $name: crate::endpoints::Endpoint<$response, $request> =
                crate::endpoints::Endpoint::Post {
                    url: $url,
                    auth: $auth,
                    content_type: crate::endpoints::ContentType::Json,
                    _types: PhantomData,
                };
        };
        ($name:ident, Put, $url:literal, $auth:literal, $content_type:path, $response:ty, $request:ty) => {
            pub const $name: crate::endpoints::Endpoint<$response, $request> =
                crate::endpoints::Endpoint::Put {
                    url: $url,
                    auth: $auth,
                    content_type: $content_type,
                    _types: PhantomData,
                };
        };
        ($name:ident, Put, $url:literal, $auth:literal, $response:ty, $request:ty) => {
            pub const $name: crate::endpoints::Endpoint<$response, $request> =
                crate::endpoints::Endpoint::Post {
                    url: $url,
                    auth: $auth,
                    content_type: crate::endpoints::ContentType::Json,
                    _types: PhantomData,
                };
        };
    }
    pub(crate) use new_endpoint;
}
