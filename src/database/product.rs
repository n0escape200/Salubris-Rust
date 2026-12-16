use rusqlite::{params, Connection, Result};

#[derive(Debug, Clone)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub description: String,
    pub type_: String,
    pub price: String,
    pub barcode: String,
    pub kcal: String,
    pub protein: String,
    pub carbs: String,
    pub fat: String,
}

pub fn init_product_table(con &Connection) -> Result<()> {
    con.execute("
        CREATE TABLE IF NOT EXISTS products (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT,
            type_ TEXT,
            price TEXT,
            barcode TEXT UNIQUE,
            kcal TEXT,
            protein TEXT,
            carbs TEXT,
            fat TEXT
        )
    ",[])?; Ok(())

pub fn insert_product(con: &Connection, product: &Product) -> Result<()> {
    con.execute("
        INSERT INTO products (name, description, type_, price, barcode, kcal, protein, carbs, fat)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
    ", params![
        product.name,
        product.description,
        product.type_,
        product.price,
        product.barcode,
        product.kcal,
        product.protein,
        product.carbs,
        product.fat
    ])?;
    Ok(())
}