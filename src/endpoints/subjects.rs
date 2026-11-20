use crate::{endpoints::macros::new_endpoint, subjects::Subjects};
use std::marker::PhantomData;

new_endpoint!(
    GET_SUBJECTS_ENDPOINT,
    Get,
    "/api/3/subjects",
    true,
    Subjects
);
