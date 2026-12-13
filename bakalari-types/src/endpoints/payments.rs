use bakalari_types_macros::new_endpoint;

//TODO: query params

new_endpoint!(
    get_class_fund_info,
    Get,
    crate::endpoints::Url::from_str("/api/3/payments/classfund"),
    true,
    Vec<crate::payments::classfund::Monthly>,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Class fund")]
    }
);

new_endpoint!(
    get_class_fund_payment_info,
    Get,
    crate::endpoints::Url::from_str("/api/3/payments/classfund/paymentsinfo"),
    true,
    crate::payments::classfund::PaymentInfo,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Class fund")]
    }
);

new_endpoint!(
    get_class_fund_summary,
    Get,
    crate::endpoints::Url::from_str("/api/3/payments/classfund/summary"),
    true,
    crate::payments::classfund::Summary,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Class fund")]
    }
);

new_endpoint!(
    get_class_fund_teacher_document_detail,
    Get,
    crate::endpoints::Url {
        path: "/api/3/payments/classfund/teacher/document/detail/{documentId}",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("documentId")]
    },
    true,
    crate::payments::classfund::TeacherDocumentDetail,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Class fund")]
    }
);

new_endpoint!(
    get_class_fund_teacher_students,
    Get,
    crate::endpoints::Url {
        path: "/api/3/payments/classfund/teacher/students/{classId}",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("classId")]
    },
    true,
    Vec<crate::payments::classfund::TeacherStudentsItem>,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Class fund")]
    }
);

new_endpoint!(
    get_class_fund_teacher_documents,
    Get,
    crate::endpoints::Url {
        path: "/api/3/payments/classfund/teacher/documents/{classId}",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("classId")]
    },
    true,
    Vec<crate::payments::classfund::TeacherDocumentsMonthly>,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Class fund")]
    }
);

new_endpoint!(
    get_class_fund_teacher_summary,
    Get,
    crate::endpoints::Url::from_str("/api/3/payments/classfund/teacher/summary"),
    true,
    crate::payments::classfund::TeacherSummary,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Class fund")]
    }
);

//————————————————————————————————————————————————————————————————————————————————————————————————————————————————————————————————————————————————

new_endpoint!(
    get_regular_payments_info,
    Get,
    crate::endpoints::Url::from_str("/api/3/payments/regularpayments"),
    true,
    Vec<crate::payments::regularpayments::Payment>,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Regular payments")]
    }
);

new_endpoint!(
    get_regular_payments_summary,
    Get,
    crate::endpoints::Url::from_str("/api/3/payments/regularpayments/summary"),
    true,
    crate::payments::regularpayments::PaymentsSummary,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Regular payments")]
    }
);

new_endpoint!(
    get_regular_payment_detail,
    Get,
    crate::endpoints::Url {
        path: "/api/3/payments/regularpayments/detail/{paymentId}",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("paymentId")]
    },
    true,
    crate::payments::regularpayments::PaymentDetail,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Regular payments")]
    }
);

new_endpoint!(
    get_regular_prescriptions,
    Get,
    crate::endpoints::Url::from_str("/api/3/payments/regularpayments/teacher/prescriptions"),
    true,
    Vec<crate::payments::regularpayments::Prescription>,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Regular payments")]
    }
);

new_endpoint!(
    get_regular_prescription_detail,
    Get,
    crate::endpoints::Url {
        path: "/api/3/payments/regularpayments/teacher/prescriptions/{prescriptionId}",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("prescriptionId")]
    },
    true,
    crate::payments::regularpayments::PrescriptionDetail,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Regular payments")]
    }
);

new_endpoint!(
    get_regular_prescription_student_detail,
    Get,
    crate::endpoints::Url {
        path: "/api/3/payments/regularpayments/teacher/prescriptions/{prescriptionId}/students/{studentId}",
        query_params: &[],
        url_params: &[
            crate::endpoints::Param::String("prescriptionId"),
            crate::endpoints::Param::String("studentId")
        ]
    },
    true,
    crate::payments::regularpayments::PrescriptionStudentDetail,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Regular payments")]
    }
);

new_endpoint!(
    get_regular_prescription_students,
    Get,
    crate::endpoints::Url {
        path: "/api/3/payments/regularpayments/teacher/prescriptions/{prescriptionId}/students",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("prescriptionId")]
    },
    true,
    Vec<crate::payments::regularpayments::PrescriptionStudent>,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Regular payments")]
    }
);
