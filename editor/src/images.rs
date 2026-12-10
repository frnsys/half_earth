use std::{cell::RefCell, path::Path};

use egui_file_dialog::{DialogState, FileDialog};
use hes_engine::flavor::ImageData;

use crate::TOASTS;

const EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];

/// A single file dialog shared by all image inputs.
/// Only one image can be picked at a time, so we
/// track which input (by id) opened the dialog.
struct ImagePicker {
    dialog: FileDialog,
    target: Option<egui::Id>,
}

thread_local! {
    static PICKER: RefCell<ImagePicker> = RefCell::new(ImagePicker {
        dialog: FileDialog::new()
            .title("Choose an image")
            .add_file_filter_extensions("Images", EXTENSIONS.to_vec())
            .default_file_filter("Images"),
        target: None,
    });
}

fn mime_for_path(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_lowercase();
    match ext.as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

fn load_image(path: &Path) -> Option<ImageData> {
    let Some(mime) = mime_for_path(path) else {
        TOASTS.lock().error(format!(
            "Unsupported image type: {}. Supported types are: {}.",
            path.display(),
            EXTENSIONS.join(", ")
        ));
        return None;
    };
    match fs_err::read(path) {
        Ok(bytes) => Some(ImageData::Data {
            bytes,
            mime: mime.to_string(),
        }),
        Err(err) => {
            TOASTS.lock().error(format!("Failed to read image: {err}"));
            None
        }
    }
}

/// Open the image file dialog for the input with the given id.
pub fn open(id: egui::Id) {
    PICKER.with_borrow_mut(|picker| {
        picker.target = Some(id);
        picker.dialog.pick_file();
    });
}

/// Render the file dialog if it was opened by the input with
/// the given id, returning the image data if one was picked.
pub fn update(ctx: &egui::Context, id: egui::Id) -> Option<ImageData> {
    PICKER.with_borrow_mut(|picker| {
        if picker.target != Some(id) {
            return None;
        }
        picker.dialog.update(ctx);
        match picker.dialog.state() {
            DialogState::Open => None,
            DialogState::Picked(_) => {
                picker.target = None;
                picker.dialog.take_picked().and_then(|path| load_image(&path))
            }
            _ => {
                picker.target = None;
                None
            }
        }
    })
}
