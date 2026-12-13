use std::marker::PhantomData;

pub enum Endpoint<Response, Request> {
    Get {
        url: Url,
        auth: bool,
        _types: PhantomData<(Response, Request)>,
    },
    Post {
        url: Url,
        auth: bool,
        content_type: ContentType,
        _types: PhantomData<(Response, Request)>,
    },
    Put {
        url: Url,
        auth: bool,
        content_type: ContentType,
        _types: PhantomData<(Response, Request)>,
    },
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum ContentType {
    Urlencoded,
    Json,
}

impl ContentType {
    pub fn to_http(&self) -> String {
        match self {
            ContentType::Urlencoded => "application/x-www-form-urlencoded".to_string(),
            ContentType::Json => "application/json".to_string(),
        }
    }
}

pub struct Url {
    pub path: &'static str,
    pub query_params: &'static [Param],
    pub url_params: &'static [Param],
}

impl Url {
    pub const fn from_str(value: &'static str) -> Self {
        Self {
            path: value,
            query_params: &[],
            url_params: &[],
        }
    }
}

impl From<&'static str> for Url {
    fn from(value: &'static str) -> Self {
        Self {
            path: value,
            query_params: &[],
            url_params: &[],
        }
    }
}

impl From<Url> for String {
    fn from(value: Url) -> Self {
        value.path.to_string()
    }
}

pub enum Param {
    String(&'static str),
    I64(&'static str),
    Bool(&'static str),
}

#[cfg(feature = "OpenAPI")]
mod open_api {
    use crate::endpoints::{ContentType, Url};
    use utoipa::{
        ToSchema,
        openapi::{HttpMethod, RefOr, Schema},
    };

    pub(crate) struct OpenAPIEndpointConfig {
        pub request_body_required: bool,
        pub request_body_description: Option<&'static str>,
        pub response_description: &'static str,
        pub deprecated: Option<bool>,
        pub extra_responses: &'static [OpenAPIExtraResponse],
        #[allow(unused)]
        pub extras: &'static [OpenAPIExtra],
    }

    #[derive(PartialEq)]
    pub(crate) enum OpenAPIExtra {
        SkipDefaultResponse,
        Tag(&'static str),
    }

    pub(crate) struct OpenAPIExtraResponse {
        pub response: fn(&mut Vec<SchemaEntry>) -> RefOr<Schema>,
        pub response_description: &'static str,
        pub content_type: ContentType,
        pub status_code: &'static str,
    }

    type SchemaEntry = (String, RefOr<Schema>);

    pub(crate) struct OpenAPIRegistration {
        pub response: fn(&mut Vec<SchemaEntry>) -> RefOr<Schema>,
        pub request: fn(&mut Vec<SchemaEntry>) -> RefOr<Schema>,
        pub content_type: ContentType,
        pub config: OpenAPIEndpointConfig,
        pub methods: &'static [HttpMethod],
        pub auth: bool,
        pub url: Url,
        pub name: &'static str,
        pub use_request_body: bool,
    }

    inventory::collect!(OpenAPIRegistration);

    pub(crate) fn collect_schema<T: ToSchema>(out: &mut Vec<SchemaEntry>) -> RefOr<Schema> {
        T::schemas(out);
        T::schema()
    }
}

#[cfg(feature = "OpenAPI")]
pub(crate) use open_api::*;
