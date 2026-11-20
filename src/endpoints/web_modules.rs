use crate::{endpoints::macros::new_endpoint, web_modules::WebModulesResponse};
use std::marker::PhantomData;

new_endpoint!(
    GET_WEBMODULES_ENDPOINT,
    Get,
    "/api/3/webmodule",
    true,
    WebModulesResponse
);
