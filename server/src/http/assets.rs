//! Browser assets embedded at compile time. Public URLs stay stable.
use axum::{http::header, response::Html};
use project_x_game_core::world::map;

const APP: &str = concat!(
    include_str!("../../../client/src/core/dom.js"),
    "\n",
    include_str!("../../../client/src/ui/world-status.js"),
    "\n",
    include_str!("../../../client/src/auth/accounts.js"),
    "\n",
    include_str!("../../../client/src/network/websocket.js"),
    "\n",
    include_str!("../../../client/src/ui/simulation-status.js"),
    "\n",
    include_str!("../../../client/src/network/movement-channel.js"),
    "\n",
);
const GRAPHICS: &str = concat!(
    include_str!("../../../client/src/game/terrain.js"),
    "\n",
    include_str!("../../../client/src/game/collision.js"),
    "\n",
    include_str!("../../../client/src/game/graphics.js"),
    "\n",
);

pub async fn index() -> Html<&'static str> {
    Html(include_str!("../../../client/index.html"))
}

pub async fn styles() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../../../client/styles/main.css"),
    )
}

pub async fn app() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        APP,
    )
}

pub async fn graphics() -> ([(header::HeaderName, &'static str); 1], String) {
    let data = serde_json::json!({
        "width": map::WIDTH,
        "height": map::HEIGHT,
        "radius": map::RADIUS,
        "solids": map::SOLIDS,
    });
    let script = format!("const PX_MAP = {data};\n{GRAPHICS}");
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        script,
    )
}

pub async fn graphics_styles() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../../../client/styles/graphics.css"),
    )
}
