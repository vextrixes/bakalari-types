use crate::{endpoints::macros::new_endpoint, misc::ApiInfo};
use std::marker::PhantomData;

new_endpoint!(GET_API_V3_INFO_ENDPOINT, Get, "/api/3", false, ApiInfo);

new_endpoint!(GET_APIS_INFO_ENDPOINT, Get, "/api", false, Vec<ApiInfo>);
