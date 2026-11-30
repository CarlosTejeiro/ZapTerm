//! Linux: let the text caret rest.
//!
//! WebKitGTK composes the whole window again every time something on screen
//! changes, and a caret that blinks is such a change twice a second. The
//! terminal keeps a hidden text field focused to receive the keyboard, whose
//! caret blinked for as long as the window was open: constant work for the
//! web process with nobody touching anything. GTK applications stop blinking
//! the caret after a few seconds without activity; WebKitGTK does not, so the
//! frontend tells us when to stop and when to start again.

use crate::error::AppError;

/// Turn the blinking of the text caret on or off (GTK's `gtk-cursor-blink`),
/// for this process only. Does nothing outside Linux, where a blinking caret
/// costs nothing worth saving.
#[tauri::command]
pub fn set_caret_blink(app: tauri::AppHandle, blink: bool) -> Result<(), AppError> {
    #[cfg(target_os = "linux")]
    app.run_on_main_thread(move || {
        use gtk::prelude::ObjectExt;
        if let Some(settings) = gtk::Settings::default() {
            settings.set_property("gtk-cursor-blink", blink);
        }
    })
    .map_err(|e| AppError::Internal(e.to_string()))?;
    #[cfg(not(target_os = "linux"))]
    let _ = (app, blink);
    Ok(())
}
