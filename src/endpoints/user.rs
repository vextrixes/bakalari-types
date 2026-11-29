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

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::user::UserInfo;
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "/",
        tag = "user",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = UserInfo
            )
        )
    )
    ]
    fn get_user_info() {}

    #[utoipa::path(
        get,
        path = "/student-at-school",
        tag = "user",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = bool
            )
        )
    )
    ]
    fn get_student_at_school() {}

    #[derive(OpenApi)]
    #[openapi(paths(get_user_info, get_student_at_school))]
    pub struct UserApi;
}
