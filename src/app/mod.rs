mod callbacks;
mod state;

use crate::AppWindow;
use crate::database::connection::Database;
use slint::ComponentHandle;
use std::path::Path;
use std::rc::Rc;

pub fn run_app(path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
    let database = Rc::new(Database::open(path)?);
    let window = AppWindow::new()?;
    state::refresh(&window, &database)?;
    let _callback_timer = callbacks::register(&window, database);

    window.run()?;
    Ok(())
}
