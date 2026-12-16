use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("File upload", "A drop zone built around a real file input. Chosen files are listed with their size and can be removed; rejected files are explained.")
        .components(&["FileUpload"])
        .demo("basic", "Drop zone", "Drop files on it, or activate it to open the file dialog. Try a file that is not an image or PDF.", basic)
        .a11y(&[
            "Dragging is never required: the zone is a label for a focusable file input, so Enter or Space opens the normal file dialog.",
            "Type and size problems are announced as an alert and name the file.",
            "Each remove button names its file.",
        ])
}

fn basic() -> Markup {
    col_with(
        16,
        Some(460),
        Field::new(
            "Scans of the document",
            FileUpload::new().multiple(true).accept("image/*,.pdf").max_size(10 * 1024 * 1024).max_files(5).hint("Images or PDF, up to 10 MB each, five files at most."),
        ),
    )
    .render()
}
