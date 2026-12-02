use laravel::http::client::Attachment;
use laravel::testing::prelude::*;

fn pdf() -> Attachment {
    Attachment::from_data(
        b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\ntrailer\n<<>>\n%%EOF".to_vec(),
        "homework.pdf",
    )
}

#[laravel::test]
async fn a_pdf_is_accepted(app: Application) {
    app.post("/api/submissions")
        .attach("file", pdf())
        .form([("student_id", "s-1"), ("assignment_id", "a-1")])
        .await
        .assert_ok()
        .assert_json_path("student_id", "s-1")
        .assert_json_path("assignment_id", "a-1")
        .assert_json_path("filename", "homework.pdf")
        .assert_json_path_where("submission_id", |id: String| id.len() == 36);
}

#[laravel::test]
async fn other_file_types_are_rejected(app: Application) {
    app.post("/api/submissions")
        .attach("file", Attachment::from_data(b"just text".to_vec(), "notes.txt"))
        .form([("student_id", "s-1"), ("assignment_id", "a-1")])
        .await
        .assert_invalid(&["file"]);
}

#[laravel::test]
async fn a_renamed_text_file_is_rejected(app: Application) {
    app.post("/api/submissions")
        .attach("file", Attachment::from_data(b"just text".to_vec(), "notes.pdf"))
        .form([("student_id", "s-1"), ("assignment_id", "a-1")])
        .await
        .assert_invalid(&["file"]);
}

#[laravel::test]
async fn missing_fields_are_rejected(app: Application) {
    app.post("/api/submissions")
        .attach("file", pdf())
        .form([("assignment_id", "a-1")])
        .await
        .assert_invalid(&["student_id"]);
}

#[laravel::test]
async fn files_over_five_megabytes_are_rejected(app: Application) {
    let mut bytes = b"%PDF-1.4\n".to_vec();
    bytes.resize(5 * 1024 * 1024 + 1, b' ');

    app.post("/api/submissions")
        .attach("file", Attachment::from_data(bytes, "big.pdf"))
        .form([("student_id", "s-1"), ("assignment_id", "a-1")])
        .await
        .assert_invalid(&["file"]);
}
