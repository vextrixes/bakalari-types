use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_user_info,
    Get,
    crate::endpoints::Url::from_str("/api/3/user"),
    true,
    crate::user::UserInfo,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Returns user info",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("User")]
    }
);

new_endpoint!(
    get_student_at_school,
    Get,
    crate::endpoints::Url::from_str("/api/3/user/student-at-school"),
    true,
    bool,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Returns if the studen is at school",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("User")]
    }
);
