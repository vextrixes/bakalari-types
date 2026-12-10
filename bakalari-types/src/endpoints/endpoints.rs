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

pub enum TEndpoint<Response, Request> {
    //TODO: better url handling. (defining api version/is base url used/query/url params)
    Get {
        url: Url,
        auth: bool,
        _types: PhantomData<fn() -> (Response, Request)>,
    },
    Post {
        url: Url,
        auth: bool,
        content_type: ContentType,
        _types: PhantomData<fn() -> (Response, Request)>,
    },
    Put {
        url: Url,
        auth: bool,
        content_type: ContentType,
        _types: PhantomData<fn() -> (Response, Request)>,
    },
}

pub enum ContentType {
    Urlencoded,
    Json,
}

pub struct Url {
    pub path: &'static str,
    pub query_params: &'static [Param],
}

impl From<Url> for String {
    fn from(value: Url) -> Self {
        value.path.to_string()
    }
}

pub enum Param {
    String(&'static str),
    DateTime(&'static str),
    I64(&'static str),
}

pub(crate) mod macros {
    macro_rules! new_endpoint {
        ($name:ident, Get, $url:literal, $auth:literal, $response:ty) => {
            pub mod $name {
                pub const ENDPOINT: crate::endpoints::Endpoint<$response, ()> =
                    crate::endpoints::Endpoint::Get {
                        url: $url,
                        auth: $auth,
                        _types: std::marker::PhantomData,
                    };
                pub type Response = $response;
                pub type Request = ();
            }
        };

        ($name:ident, Post, $url:literal, $auth:literal, $content_type:path, $response:ty, $request:ty) => {
            pub mod $name {
                pub const ENDPOINT: crate::endpoints::Endpoint<$response, $request> =
                    crate::endpoints::Endpoint::Post {
                        url: $url,
                        auth: $auth,
                        content_type: $content_type,
                        _types: std::marker::PhantomData,
                    };
                pub type Response = $response;
                pub type Request = $request;
            }
        };
        ($name:ident, Post, $url:literal, $auth:literal, $response:ty, $request:ty) => {
            pub mod $name {
                pub const ENDPOINT: crate::endpoints::Endpoint<$response, $request> =
                    crate::endpoints::Endpoint::Post {
                        url: $url,
                        auth: $auth,
                        content_type: crate::endpoints::ContentType::Json,
                        _types: std::marker::PhantomData,
                    };
                pub type Response = $response;
                pub type Request = $request;
            }
        };

        ($name:ident, Put, $url:literal, $auth:literal, $content_type:path, $response:ty, $request:ty) => {
            pub mod $name {
                pub const ENDPOINT: crate::endpoints::Endpoint<$response, $request> =
                    crate::endpoints::Endpoint::Put {
                        url: $url,
                        auth: $auth,
                        content_type: $content_type,
                        _types: std::marker::PhantomData,
                    };
                pub type Response = $response;
                pub type Request = $request;
            }
        };
        ($name:ident, Put, $url:literal, $auth:literal, $response:ty, $request:ty) => {
            pub mod $name {
                pub const ENDPOINT: crate::endpoints::Endpoint<$response, $request> =
                    crate::endpoints::Endpoint::Put {
                        url: $url,
                        auth: $auth,
                        content_type: crate::endpoints::ContentType::Json,
                        _types: std::marker::PhantomData,
                    };
                pub type Response = $response;
                pub type Request = $request;
            }
        };
    }
    pub(crate) use new_endpoint;
}
