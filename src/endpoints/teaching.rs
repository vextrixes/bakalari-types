use crate::{endpoints::macros::new_endpoint, teaching::Teaching};
use std::marker::PhantomData;

new_endpoint!(
    GET_TEACHING_ENDPOINT,
    Get,
    "/api/3/subjects/themes/{subjectId}",
    true,
    Teaching
);
