use crate::{endpoints::macros::new_endpoint, timetable::Timetable};
use std::marker::PhantomData;

new_endpoint!(
    GET_PERMAMENT_TIMETABLE_ENDPOINT,
    Get,
    "/api/3/timetable/permanent",
    true,
    Timetable
);

new_endpoint!(
    GET_PERMAMENT_TIMETABLE_CLASS_ENDPOINT,
    Get,
    "/api/3/timetable/permanent/class/{classId}",
    true,
    Timetable
);

new_endpoint!(
    GET_WEEK_TIMETABLE_ENDPOINT,
    Get,
    "/api/3/timetable/actual",
    true,
    Timetable
);

new_endpoint!(
    GET_WEEK_TIMETABLE_CLASS_ENDPOINT,
    Get,
    "/api/3/timetable/actual/class/{classId}",
    true,
    Timetable
);
