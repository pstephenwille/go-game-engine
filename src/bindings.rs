use wasm_bindgen::prelude::{JsError, JsValue, wasm_bindgen};

use crate::game_record::{GameRecord, Point};

#[wasm_bindgen(js_name = checkPlacement)]
pub fn check_placement(game_record: JsValue, point: JsValue) -> Result<Option<String>, JsError> {
    let game_record = read_game_record(game_record)?;
    let point: Point = serde_wasm_bindgen::from_value(point)
        .map_err(|error| JsError::new(&format!("The Point cannot be read: {error}")))?;
    let problem = crate::check_placement(&game_record, point)?;
    Ok(problem.map(|problem| problem.code().to_owned()))
}

#[wasm_bindgen(js_name = stonesOnBoard)]
pub fn stones_on_board(game_record: JsValue) -> Result<JsValue, JsError> {
    let stones = crate::stones_on_board(&read_game_record(game_record)?)?;
    Ok(serde_wasm_bindgen::to_value(&stones)?)
}

#[wasm_bindgen(js_name = gameEnd)]
pub fn game_end(game_record: JsValue) -> Result<JsValue, JsError> {
    let game_end = crate::game_end(&read_game_record(game_record)?)?;
    Ok(serde_wasm_bindgen::to_value(&game_end)?)
}

#[wasm_bindgen]
pub fn score(game_record: JsValue) -> Result<JsValue, JsError> {
    let score = crate::score(&read_game_record(game_record)?)?;
    Ok(serde_wasm_bindgen::to_value(&score)?)
}

fn read_game_record(game_record: JsValue) -> Result<GameRecord, JsError> {
    serde_wasm_bindgen::from_value(game_record)
        .map_err(|error| JsError::new(&format!("The Game Record cannot be read: {error}")))
}
