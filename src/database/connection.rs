use super::{DatabaseError, Product, ScaleEntry};
use chrono::{Local, SecondsFormat};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;

pub struct Database {
    connection: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DatabaseError> {
        let connection = Connection::open(path)?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS products (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL CHECK (trim(name) <> ''),
                category TEXT NOT NULL DEFAULT 'Other',
                kcal INTEGER NOT NULL CHECK (kcal >= 0),
                protein REAL NOT NULL CHECK (protein >= 0),
                fats REAL NOT NULL CHECK (fats >= 0),
                carbs REAL NOT NULL CHECK (carbs >= 0)
            );
            CREATE TABLE IF NOT EXISTS scale_entries (
                id INTEGER PRIMARY KEY,
                logged_at TEXT NOT NULL,
                local_day TEXT NOT NULL,
                occurred_at_epoch INTEGER NOT NULL,
                grams INTEGER NOT NULL CHECK (grams > 0),
                product_name TEXT NOT NULL,
                kcal REAL NOT NULL CHECK (kcal >= 0),
                protein REAL NOT NULL CHECK (protein >= 0),
                fats REAL NOT NULL CHECK (fats >= 0),
                carbs REAL NOT NULL CHECK (carbs >= 0)
            );
            CREATE INDEX IF NOT EXISTS scale_entries_local_day
                ON scale_entries (local_day, occurred_at_epoch DESC);",
        )?;
        Ok(Self { connection })
    }

    pub fn create_product(
        &self,
        name: &str,
        category: &str,
        kcal: i32,
        protein: f64,
        fats: f64,
        carbs: f64,
    ) -> Result<i32, DatabaseError> {
        validate_product(name, kcal, protein, fats, carbs)?;
        self.connection.execute(
            "INSERT INTO products (name, category, kcal, protein, fats, carbs)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                name.trim(),
                normalized_category(category),
                kcal,
                protein,
                fats,
                carbs
            ],
        )?;
        Ok(self.connection.last_insert_rowid() as i32)
    }

    pub fn list_products(&self) -> Result<Vec<Product>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "SELECT id, name, category, kcal, protein, fats, carbs
             FROM products ORDER BY name COLLATE NOCASE, id",
        )?;
        let products = statement
            .query_map([], |row| {
                Ok(Product {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    category: row.get(2)?,
                    kcal: row.get(3)?,
                    protein: row.get(4)?,
                    fats: row.get(5)?,
                    carbs: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(products)
    }

    pub fn update_product(
        &self,
        id: i32,
        name: &str,
        category: &str,
        kcal: i32,
        protein: f64,
        fats: f64,
        carbs: f64,
    ) -> Result<(), DatabaseError> {
        validate_product(name, kcal, protein, fats, carbs)?;
        let changed = self.connection.execute(
            "UPDATE products
             SET name = ?1, category = ?2, kcal = ?3, protein = ?4, fats = ?5, carbs = ?6
             WHERE id = ?7",
            params![
                name.trim(),
                normalized_category(category),
                kcal,
                protein,
                fats,
                carbs,
                id
            ],
        )?;
        if changed == 0 {
            return Err(DatabaseError::NotFound("Product no longer exists."));
        }
        Ok(())
    }

    pub fn delete_product(&self, id: i32) -> Result<(), DatabaseError> {
        let changed = self
            .connection
            .execute("DELETE FROM products WHERE id = ?1", [id])?;
        if changed == 0 {
            return Err(DatabaseError::NotFound("Product no longer exists."));
        }
        Ok(())
    }

    pub fn create_scale_entry(&self, product_id: i32, grams: i32) -> Result<i32, DatabaseError> {
        if grams <= 0 {
            return Err(DatabaseError::InvalidInput(
                "Weight must be greater than zero.",
            ));
        }

        let product = self
            .connection
            .query_row(
                "SELECT name, kcal, protein, fats, carbs FROM products WHERE id = ?1",
                [product_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i32>(1)?,
                        row.get::<_, f64>(2)?,
                        row.get::<_, f64>(3)?,
                        row.get::<_, f64>(4)?,
                    ))
                },
            )
            .optional()?
            .ok_or(DatabaseError::NotFound(
                "Selected product no longer exists.",
            ))?;

        let now = Local::now();
        let logged_at = now.to_rfc3339_opts(SecondsFormat::Secs, false);
        let local_day = now.format("%Y-%m-%d").to_string();
        self.connection.execute(
            "INSERT INTO scale_entries
                (logged_at, local_day, occurred_at_epoch, grams, product_name, kcal, protein, fats, carbs)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                logged_at,
                local_day,
                now.timestamp(),
                grams,
                product.0,
                product.1,
                product.2,
                product.3,
                product.4
            ],
        )?;
        Ok(self.connection.last_insert_rowid() as i32)
    }

    pub fn list_scale_entries_for_day(
        &self,
        local_day: &str,
    ) -> Result<Vec<ScaleEntry>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "SELECT id, logged_at, product_name, grams, kcal, protein, fats, carbs
             FROM scale_entries
             WHERE local_day = ?1
             ORDER BY occurred_at_epoch DESC, id DESC",
        )?;
        let entries = statement
            .query_map([local_day], |row| {
                Ok(ScaleEntry {
                    id: row.get(0)?,
                    logged_at: row.get(1)?,
                    product_name: row.get(2)?,
                    grams: row.get(3)?,
                    kcal: row.get(4)?,
                    protein: row.get(5)?,
                    fats: row.get(6)?,
                    carbs: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    pub fn update_scale_entry(&self, id: i32, grams: i32) -> Result<(), DatabaseError> {
        if grams <= 0 {
            return Err(DatabaseError::InvalidInput(
                "Weight must be greater than zero.",
            ));
        }
        let changed = self.connection.execute(
            "UPDATE scale_entries SET grams = ?1 WHERE id = ?2",
            params![grams, id],
        )?;
        if changed == 0 {
            return Err(DatabaseError::NotFound("Scale entry no longer exists."));
        }
        Ok(())
    }

    pub fn delete_scale_entry(&self, id: i32) -> Result<(), DatabaseError> {
        let changed = self
            .connection
            .execute("DELETE FROM scale_entries WHERE id = ?1", [id])?;
        if changed == 0 {
            return Err(DatabaseError::NotFound("Scale entry no longer exists."));
        }
        Ok(())
    }
}

fn validate_product(
    name: &str,
    kcal: i32,
    protein: f64,
    fats: f64,
    carbs: f64,
) -> Result<(), DatabaseError> {
    if name.trim().is_empty() {
        return Err(DatabaseError::InvalidInput("Product name is required."));
    }
    if kcal < 0
        || [protein, fats, carbs]
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err(DatabaseError::InvalidInput(
            "Nutrition values must be finite and non-negative.",
        ));
    }
    Ok(())
}

fn normalized_category(category: &str) -> &str {
    if category.trim().is_empty() {
        "Other"
    } else {
        category.trim()
    }
}
