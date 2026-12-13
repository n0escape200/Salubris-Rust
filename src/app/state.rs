use crate::database::connection::Database;
use crate::database::{DatabaseError, Product};
use crate::{AppData, AppWindow, ProductRecord, ScaleRecord};
use chrono::Local;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

pub(super) fn refresh(window: &AppWindow, database: &Database) -> Result<(), DatabaseError> {
    let products = database.list_products()?;
    let today = Local::now().format("%Y-%m-%d").to_string();
    let entries = database.list_scale_entries_for_day(&today)?;

    let entries_for_ui = entries
        .iter()
        .map(|entry| {
            let logged_at = chrono::DateTime::parse_from_rfc3339(&entry.logged_at)
                .map_err(|_| {
                    DatabaseError::InvalidStoredData(
                        "A saved scale entry has an invalid timestamp.",
                    )
                })?
                .with_timezone(&Local)
                .format("%H:%M")
                .to_string();
            Ok(ScaleRecord {
                id: entry.id,
                logged_at: logged_at.into(),
                product_name: entry.product_name.clone().into(),
                grams: entry.grams,
                kcal: entry.kcal as f32,
                protein: entry.protein as f32,
                fats: entry.fats as f32,
                carbs: entry.carbs as f32,
            })
        })
        .collect::<Result<Vec<_>, DatabaseError>>()?;

    let data = window.global::<AppData>();
    data.set_product_names(ModelRc::new(VecModel::from(
        products
            .iter()
            .map(|product| SharedString::from(product.name.as_str()))
            .collect::<Vec<_>>(),
    )));
    data.set_products(ModelRc::new(VecModel::from(
        products.iter().map(to_slint_product).collect::<Vec<_>>(),
    )));
    data.set_today_entries(ModelRc::new(VecModel::from(entries_for_ui)));
    data.set_current_day(today.into());
    Ok(())
}

fn to_slint_product(product: &Product) -> ProductRecord {
    ProductRecord {
        id: product.id,
        name: product.name.clone().into(),
        category: product.category.clone().into(),
        kcal: product.kcal,
        protein: product.protein as f32,
        fats: product.fats as f32,
        carbs: product.carbs as f32,
    }
}
