use crate::{endpoints::macros::new_endpoint, user::UserInfo};
use std::marker::PhantomData;

new_endpoint!(GET_USER_INFO_ENDPOINT, Get, "/api/3/user", true, UserInfo);

new_endpoint!(
    GET_STUDENT_AT_SCHOOL_ENDPOINT,
    Get,
    "/api/3/user/student-at-school",
    true,
    bool
);
