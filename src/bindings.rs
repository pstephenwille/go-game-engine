use wasm_bindgen::prelude::{JsError, JsValue, wasm_bindgen};

use crate::game_record::{GameRecord, Move, Point};

#[wasm_bindgen(js_name = checkMove)]
pub fn check_move(game_record: JsValue, next_move: JsValue) -> Result<Option<String>, JsError> {
    let game_record = read_game_record(game_record)?;
    let next_move: Move = serde_wasm_bindgen::from_value(next_move)
        .map_err(|error| JsError::new(&format!("The Move cannot be read: {error}")))?;
    let problem = crate::check_move(&game_record, &next_move)?;
    Ok(problem.map(|problem| problem.code().to_owned()))
}

#[wasm_bindgen(js_name = colorToMove)]
pub fn color_to_move(game_record: JsValue) -> Result<JsValue, JsError> {
    let color = crate::color_to_move(&read_game_record(game_record)?)?;
    Ok(serde_wasm_bindgen::to_value(&color)?)
}

#[wasm_bindgen(js_name = dueMove)]
pub fn due_move(game_record: JsValue) -> Result<JsValue, JsError> {
    let due_move = crate::due_move(&read_game_record(game_record)?)?;
    Ok(serde_wasm_bindgen::to_value(&due_move)?)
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

#[wasm_bindgen(js_name = connectedStones)]
pub fn connected_stones(game_record: JsValue, point: JsValue) -> Result<JsValue, JsError> {
    let game_record = read_game_record(game_record)?;
    let point: Point = serde_wasm_bindgen::from_value(point)
        .map_err(|error| JsError::new(&format!("The Point cannot be read: {error}")))?;
    let stones = crate::connected_stones(&game_record, point)?;
    Ok(serde_wasm_bindgen::to_value(&stones)?)
}

#[wasm_bindgen]
pub fn captures(game_record: JsValue) -> Result<JsValue, JsError> {
    let captures = crate::captures(&read_game_record(game_record)?)?;
    Ok(serde_wasm_bindgen::to_value(&captures)?)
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
