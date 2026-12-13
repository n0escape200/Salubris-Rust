# Salubris

Salubris is a lightweight food journal built with Rust, SQLite, and Slint. It lets you maintain a food library, record food by weight, and review today's logged entries.

## Features

- Save product nutrition per 100 g: kcal, protein, fats, and carbs.
- Add, edit, and delete products.
- Create scale entries with the current local date and time and a weight in grams.
- Edit or delete scale entries and view today's food history.
- Preserve each entry's product name and nutrition snapshot when its product is later edited or deleted.

## Build and run

```sh
cargo build
cargo run
```

On desktop, the SQLite database defaults to `salubris.sqlite` in the current directory. Set `SALUBRIS_DB_PATH` to use another file:

```sh
SALUBRIS_DB_PATH=/path/to/salubris.sqlite cargo run
```

On Android, the database is stored in the app's private data directory.

## Test

```sh
cargo test
```

## Screenshots

![Salubris Home page with larger, bolder text and opaque black system bars](screenshots/salubris-home.png)

![Scale page with larger, bolder text](screenshots/salubris-scale.png)

![Scale-entry modal with larger text, product selector, and numeric weight field](screenshots/scale-entry-modal.png)

![Products page with larger, bolder text](screenshots/salubris-products.png)

![Add Product modal with its vertically stacked fields](screenshots/add-product-modal.png)
