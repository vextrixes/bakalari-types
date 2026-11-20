use crate::{
    authentication::{LoginRequest, LoginSuccess, OpenIdDiscovery},
    endpoints::{ContentType, macros::new_endpoint},
};
use std::marker::PhantomData;

new_endpoint!(
    POST_LOGIN_ENDPOINT,
    Post,
    "/api/login",
    false,
    ContentType::Urlencoded,
    LoginSuccess,
    LoginRequest
);

new_endpoint!(
    GET_OPEN_ID_DISCOVERY_ENDPOINT,
    Get,
    "/.well-known/openid-configuration",
    false,
    OpenIdDiscovery
);

new_endpoint!(
    GET_LOGIN_TOKEN_ENDPOINT,
    Get,
    "/api/3/logintoken",
    true,
    String
);
