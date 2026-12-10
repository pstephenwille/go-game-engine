use wasm_bindgen::prelude::{JsError, JsValue, wasm_bindgen};

use crate::game_record::{GameRecord, Point};

#[wasm_bindgen(js_name = checkPlacement)]
pub fn check_placement(game_record: JsValue, point: JsValue) -> Result<Option<String>, JsError> {
    let game_record: GameRecord = serde_wasm_bindgen::from_value(game_record)
        .map_err(|error| JsError::new(&format!("The Game Record cannot be read: {error}")))?;
    let point: Point = serde_wasm_bindgen::from_value(point)
        .map_err(|error| JsError::new(&format!("The Point cannot be read: {error}")))?;
    let problem = crate::check_placement(&game_record, point)?;
    Ok(problem.map(|problem| problem.code().to_owned()))
}
