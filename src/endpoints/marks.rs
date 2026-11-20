use crate::{
    endpoints::{ContentType, macros::new_endpoint},
    marks::Marks,
};
use std::marker::PhantomData;

new_endpoint!(
    POST_CONFIRM_MARKS_ENDPOINT,
    Post,
    "/api/3/marks/SetClassificationConfirmation",
    true,
    ContentType::Json,
    (),
    Vec<String>
);

new_endpoint!(
    GET_COUNT_NEW_MARKS_ENDPOINT,
    Get,
    "/api/3/marks/count-new",
    true,
    i64
);

new_endpoint!(GET_MARKS_ENDPOINT, Get, "/api/3/marks", true, Marks);
