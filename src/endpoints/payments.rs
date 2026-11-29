use crate::{
    endpoints::macros::new_endpoint,
    payments::{
        classfund::{
            Monthly, PaymentInfo, Summary, TeacherDocumentDetail, TeacherDocumentsMonthly,
            TeacherStudentsItem, TeacherSummary,
        },
        regularpayments::{
            Payment, PaymentDetail, PaymentsSummary, Prescription, PrescriptionDetail,
            PrescriptionStudent, PrescriptionStudentDetail,
        },
    },
};
use std::marker::PhantomData;

new_endpoint!(
    GET_CLASS_FUND_PAYMENT_INFO_ENDPOINT,
    Get,
    "/api/3/payments/classfund/paymentsinfo",
    true,
    PaymentInfo
);

new_endpoint!(
    GET_EGULAR_PAYMENTS_INFO_ENDPOINT,
    Get,
    "/api/3/payments/regularpayments",
    true,
    Vec<Payment>
);

new_endpoint!(
    GET_REGULAR_PAYMENTS_SUMMARY_ENDPOINT,
    Get,
    "/api/3/payments/regularpayments/summary",
    true,
    PaymentsSummary
);

new_endpoint!(
    GET_CLASS_FUND_INFO_ENDPOINT,
    Get,
    "/api/3/payments/classfund",
    true,
    Vec<Monthly>
);

new_endpoint!(
    GET_CLASS_FUND_SUMMARY_ENDPOINT,
    Get,
    "/api/3/payments/classfund/summary",
    true,
    Summary
);

new_endpoint!(
    GET_REGULAR_PAYMENT_DETAIL_ENDPOINT,
    Get,
    "/api/3/payments/regularpayments/detail/{paymentId}",
    true,
    PaymentDetail
);

new_endpoint!(
    GET_CLASS_FUND_TEACHER_DOCUMENT_DETAIL_ENDPOINT,
    Get,
    "/api/3/payments/classfund/teacher/document/detail/{documentId}",
    true,
    TeacherDocumentDetail
);

new_endpoint!(
    GET_REGULAR_PRESCRIPTIONS_ENDPOINT,
    Get,
    "/api/3/payments/regularpayments/teacher/prescriptions",
    true,
    Vec<Prescription>
);

new_endpoint!(
    GET_CLASS_FUND_TEACHER_STUDENTS_ENDPOINT,
    Get,
    "/api/3/payments/classfund/teacher/students/{classId}",
    true,
    Vec<TeacherStudentsItem>
);

new_endpoint!(
    GET_CLASS_FUND_TEACHER_DOCUMENTS_ENDPOINT,
    Get,
    "/api/3/payments/classfund/teacher/documents/{classId}",
    true,
    Vec<TeacherDocumentsMonthly>
);

new_endpoint!(
    GET_CLASS_FUND_TEACHER_SUMMARY_ENDPOINT,
    Get,
    "/api/3/payments/classfund/teacher/summary",
    true,
    TeacherSummary
);

new_endpoint!(
    GET_REGULAR_PRESCRIPTION_DETAIL_ENDPOINT,
    Get,
    "/api/3/payments/regularpayments/teacher/prescriptions/{prescriptionId}",
    true,
    PrescriptionDetail
);

new_endpoint!(
    GET_REGULAR_PRESCRIPTION_STUDENT_DETAIL_ENDPOINT,
    Get,
    "/api/3/payments/regularpayments/teacher/prescriptions/{prescriptionId}/students/{studentId}",
    true,
    PrescriptionStudentDetail
);

new_endpoint!(
    GET_REGULAR_PRESCRIPTION_STUDENTS_ENDPOINT,
    Get,
    "/api/3/payments/regularpayments/teacher/prescriptions/{prescriptionId}/students",
    true,
    Vec<PrescriptionStudent>
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::payments::{
        classfund::{
            Monthly, PaymentInfo, Summary, TeacherDocumentDetail, TeacherDocumentsMonthly,
            TeacherStudentsItem, TeacherSummary,
        },
        regularpayments::{
            Payment, PaymentDetail, PaymentsSummary, Prescription, PrescriptionDetail,
            PrescriptionStudent, PrescriptionStudentDetail,
        },
    };
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "classfund/paymentsinfo",
        tag = "payments",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = PaymentInfo
            )
        )
    )
    ]
    fn get_class_fund_payment_info() {}

    #[utoipa::path(
        get,
        path = "regularpayments",
        tag = "payments",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Vec<Payment>
            )
        )
    )
    ]
    fn get_regular_payments_info() {}

    #[utoipa::path(
        get,
        path = "regularpayments/summary",
        tag = "payments",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = PaymentsSummary
            )
        )
    )
    ]
    fn get_regular_payments_summary() {}

    #[utoipa::path(
        get,
        path = "classfund",
        tag = "payments",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Vec<Monthly>
            )
        )
    )
    ]
    fn get_class_fund_info() {}

    #[utoipa::path(
        get,
        path = "classfund/summary",
        tag = "payments",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Summary
            )
        )
    )
    ]
    fn get_class_fund_summary() {}

    #[utoipa::path(
        get,
        path = "regularpayments/detail/{paymentId}",
        tag = "payments",
        security(("bearerAuth" = [])),
        params(
            (
                "paymentId" = String,
                description = "Payment Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = PaymentDetail
            )
        )
    )
    ]
    fn get_regular_payment_detail() {}

    #[utoipa::path(
        get,
        path = "classfund/teacher/document/detail/{documentId}",
        tag = "payments",
        security(("bearerAuth" = [])),
        params(
            (
                "documentId" = String,
                description = "Document Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = TeacherDocumentDetail
            )
        )
    )
    ]
    fn get_class_fund_teacher_document_detail() {}

    #[utoipa::path(
        get,
        path = "regularpayments/teacher/prescriptions",
        tag = "payments",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Vec<Prescription>
            )
        )
    )
    ]
    fn get_regular_prescriptions() {}

    #[utoipa::path(
        get,
        path = "classfund/teacher/students/{classId}",
        tag = "payments",
        security(("bearerAuth" = [])),
        params(
            (
                "classId" = String,
                description = "Class Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = Vec<TeacherStudentsItem>
            )
        )
    )
    ]
    fn get_class_fund_teacher_students() {}

    #[utoipa::path(
        get,
        path = "classfund/teacher/documents/{classId}",
        tag = "payments",
        security(("bearerAuth" = [])),
        params(
            (
                "classId" = String,
                description = "Class Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = Vec<TeacherDocumentsMonthly>
            )
        )
    )
    ]
    fn get_class_fund_teacher_documents() {}

    #[utoipa::path(
        get,
        path = "classfund/teacher/summary",
        tag = "payments",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = TeacherSummary
            )
        )
    )
    ]
    fn get_class_fund_teacher_summary() {}

    #[utoipa::path(
        get,
        path = "regularpayments/teacher/prescriptions/{prescriptionId}",
        tag = "payments",
        security(("bearerAuth" = [])),
        params(
            (
                "prescriptionId" = String,
                description = "Prescription Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = PrescriptionDetail
            )
        )
    )
    ]
    fn get_regular_prescription_detail() {}

    #[utoipa::path(
        get,
        path = "regularpayments/teacher/prescriptions/{prescriptionId}/students/{studentId}",
        tag = "payments",
        security(("bearerAuth" = [])),
        params(
            (
                "prescriptionId" = String,
                description = "Prescription Id"
            ),
            (
                "studentId" = String,
                description = "Student Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = PrescriptionStudentDetail
            )
        )
    )
    ]
    fn get_regular_prescription_student_detail() {}

    #[utoipa::path(
        get,
        path = "regularpayments/teacher/prescriptions/{prescriptionId}/students",
        tag = "payments",
        security(("bearerAuth" = [])),
        params(
            (
                "prescriptionId" = String,
                description = "Prescription Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = Vec<PrescriptionStudent>
            )
        )
    )
    ]
    fn get_regular_prescription_students() {}

    #[derive(OpenApi)]
    #[openapi(paths(
        get_class_fund_payment_info,
        get_regular_payments_info,
        get_regular_payments_summary,
        get_class_fund_info,
        get_class_fund_summary,
        get_regular_payment_detail,
        get_class_fund_teacher_document_detail,
        get_regular_prescriptions,
        get_class_fund_teacher_students,
        get_class_fund_teacher_documents,
        get_class_fund_teacher_summary,
        get_regular_prescription_detail,
        get_regular_prescription_student_detail,
        get_regular_prescription_students
    ))]
    pub struct PaymentsApi;
}
