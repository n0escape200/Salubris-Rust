use super::connection::Database;
use chrono::Local;

fn database() -> Database {
    Database::open(":memory:").expect("in-memory database should open")
}

#[test]
fn product_and_scale_entry_crud_preserve_a_snapshot_after_product_deletion() {
    let database = database();
    let product_id = database
        .create_product("Banana", "Fruit", 89, 1.1, 0.3, 23.0)
        .unwrap();
    let entry_id = database.create_scale_entry(product_id, 150).unwrap();
    let today = Local::now().format("%Y-%m-%d").to_string();

    database
        .update_product(product_id, "Ripe banana", "Fruit", 90, 1.2, 0.4, 22.0)
        .unwrap();
    database.delete_product(product_id).unwrap();

    assert!(database.list_products().unwrap().is_empty());
    let entries = database.list_scale_entries_for_day(&today).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].id, entry_id);
    assert_eq!(entries[0].product_name, "Banana");
    assert_eq!(entries[0].grams, 150);
    assert_eq!(entries[0].kcal, 89.0);

    database.update_scale_entry(entry_id, 200).unwrap();
    assert_eq!(
        database.list_scale_entries_for_day(&today).unwrap()[0].grams,
        200
    );
    database.delete_scale_entry(entry_id).unwrap();
    assert!(
        database
            .list_scale_entries_for_day(&today)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn invalid_products_and_weights_are_rejected() {
    let database = database();
    assert!(
        database
            .create_product(" ", "Other", 0, 0.0, 0.0, 0.0)
            .is_err()
    );
    let product_id = database
        .create_product("Apple", "Fruit", 52, 0.3, 0.2, 14.0)
        .unwrap();
    assert!(database.create_scale_entry(product_id, 0).is_err());
    assert!(
        database
            .update_product(product_id, "Apple", "Fruit", 52, f64::NAN, 0.2, 14.0)
            .is_err()
    );
}

#[test]
fn scale_entries_are_filtered_by_local_day() {
    let database = database();
    let product_id = database
        .create_product("Apple", "Fruit", 52, 0.3, 0.2, 14.0)
        .unwrap();
    database.create_scale_entry(product_id, 100).unwrap();

    assert!(
        database
            .list_scale_entries_for_day("1900-01-01")
            .unwrap()
            .is_empty()
    );
}
