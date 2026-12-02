use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde_json::{Value, json};

#[laravel::input]
#[validate(anyone)]
pub struct NewSubmission {
    #[validate(required)]
    pub student_id: String,
    #[validate(required)]
    pub assignment_id: String,
    #[validate(required, mimes("pdf"), extensions("pdf"), max_kilobytes(5120))]
    pub file: UploadedFile,
}

pub async fn store(Valid(input): Valid<NewSubmission>) -> Json<Value> {
    Json(json!({
        "message": "Submission uploaded successfully.",
        "submission_id": laravel::str::uuid().to_string(),
        "student_id": input.student_id,
        "assignment_id": input.assignment_id,
        "filename": input.file.client_name(),
    }))
}
