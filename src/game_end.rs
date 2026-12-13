use serde::{Deserialize, Serialize};

use crate::stone::Color;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "kebab-case")]
pub enum GameEnd {
    Passes,
    Acceptance,
    #[serde(rename_all = "camelCase")]
    Resignation {
        resigned_color: Color,
    },
}
