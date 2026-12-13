#[derive(Clone, Debug, PartialEq)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub category: String,
    pub kcal: i32,
    pub protein: f64,
    pub fats: f64,
    pub carbs: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScaleEntry {
    pub id: i32,
    pub logged_at: String,
    pub product_name: String,
    pub grams: i32,
    pub kcal: f64,
    pub protein: f64,
    pub fats: f64,
    pub carbs: f64,
}
