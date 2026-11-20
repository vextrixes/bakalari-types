use crate::{endpoints::macros::new_endpoint, homeworks::Homeworks};
use std::marker::PhantomData;

new_endpoint!(
    GET_HOMEWORKS_COUNT_ENDPOINT,
    Get,
    "/api/3/homeworks/count-actual",
    true,
    i64
);

// ID = homework ID (String)
// finished = homework state (bool)
new_endpoint!(
    GET_HOMEWORK_DONE_ENDPOINT,
    Get,
    "/api/3/homeworks/{id}/student-done/{finished}",
    true,
    bool
);

// Query 'from' and 'to' (Datetime)
new_endpoint!(
    GET_HOMEWORKS_ENDPOINT,
    Get,
    "/api/3/homeworks",
    true,
    Homeworks
);
