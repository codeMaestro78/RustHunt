use crate::pricing::rate;

pub fn shipping_receipt(weight_grams: u32) -> String {
    format!("{weight_grams} g | {} cents", rate(weight_grams))
}
