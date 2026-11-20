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
