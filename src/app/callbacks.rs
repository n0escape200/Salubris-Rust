use super::state;
use crate::database::DatabaseError;
use crate::database::connection::Database;
use crate::{AppData, AppWindow, Logic};
use slint::{ComponentHandle, Timer, TimerMode, Weak};
use std::rc::Rc;
use std::time::Duration;

pub(super) fn register(window: &AppWindow, database: Rc<Database>) -> Timer {
    let weak_window = window.as_weak();
    let refresh_database = database.clone();
    window.global::<Logic>().on_refresh(move || {
        if let Some(window) = weak_window.upgrade() {
            match state::refresh(&window, &refresh_database) {
                Ok(()) => window.global::<AppData>().set_error_message("".into()),
                Err(error) => show_error(&window, error),
            }
        }
    });

    let weak_window = window.as_weak();
    let save_database = database.clone();
    window.global::<Logic>().on_save_product(
        move |id, name, category, kcal, protein, fats, carbs| {
            let result = if id == 0 {
                save_database.create_product(
                    name.as_str(),
                    category.as_str(),
                    kcal,
                    protein as f64,
                    fats as f64,
                    carbs as f64,
                )
            } else {
                save_database
                    .update_product(
                        id,
                        name.as_str(),
                        category.as_str(),
                        kcal,
                        protein as f64,
                        fats as f64,
                        carbs as f64,
                    )
                    .map(|()| id)
            };
            finish_operation(&weak_window, &save_database, result.map(|_| ()))
        },
    );

    let weak_window = window.as_weak();
    let delete_database = database.clone();
    window.global::<Logic>().on_delete_product(move |id| {
        finish_operation(
            &weak_window,
            &delete_database,
            delete_database.delete_product(id),
        )
    });

    let weak_window = window.as_weak();
    let add_database = database.clone();
    window
        .global::<Logic>()
        .on_add_scale_entry(move |product_id, grams| {
            finish_operation(
                &weak_window,
                &add_database,
                add_database
                    .create_scale_entry(product_id, grams)
                    .map(|_| ()),
            )
        });

    let weak_window = window.as_weak();
    let update_database = database.clone();
    window
        .global::<Logic>()
        .on_update_scale_entry(move |id, grams| {
            finish_operation(
                &weak_window,
                &update_database,
                update_database.update_scale_entry(id, grams),
            )
        });

    let remove_entry_database = database.clone();
    let weak_window = window.as_weak();
    window.global::<Logic>().on_delete_scale_entry(move |id| {
        finish_operation(
            &weak_window,
            &remove_entry_database,
            remove_entry_database.delete_scale_entry(id),
        )
    });

    let timer_window = window.as_weak();
    let timer_database = database;
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_secs(60), move || {
        if let Some(window) = timer_window.upgrade() {
            if let Err(error) = state::refresh(&window, &timer_database) {
                show_error(&window, error);
            }
        }
    });
    timer
}

fn finish_operation(
    window: &Weak<AppWindow>,
    database: &Database,
    result: Result<(), DatabaseError>,
) -> bool {
    match result {
        Ok(()) => match window.upgrade() {
            Some(window) => match state::refresh(&window, database) {
                Ok(()) => {
                    window.global::<AppData>().set_error_message("".into());
                    true
                }
                Err(error) => {
                    show_error(&window, error);
                    false
                }
            },
            None => false,
        },
        Err(error) => {
            if let Some(window) = window.upgrade() {
                show_error(&window, error);
            }
            false
        }
    }
}

fn show_error(window: &AppWindow, error: impl std::fmt::Display) {
    window
        .global::<AppData>()
        .set_error_message(error.to_string().into());
}
