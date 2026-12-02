use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::mahjong::discard::{self, Suggestion};
use crate::actions::mahjong::tai::{self, Flower, TaiContext, Underwater, Wind};
use crate::actions::mahjong::tile::Tile;
use crate::actions::mahjong::winning::{Counts, Decomposition, decompositions};
use crate::http::errors::invalid;

const HAND_SIZE: usize = 17;

struct Round {
    hand: Counts,
    on_table: Counts,
    ctx: TaiContext,
}

pub async fn check_winning(request: Request) -> Response {
    let round = match parse(&request.json::<Value>().unwrap_or(Value::Null)) {
        Ok(round) => round,
        Err(response) => return response,
    };

    let best = decompositions(&round.hand)
        .into_iter()
        .map(|decomposition| (tai::calculate_tai(&decomposition, &round.ctx), decomposition))
        .max_by_key(|(items, _)| tai::total(items));

    let Some((items, _)): Option<(Vec<_>, Decomposition)> = best else {
        return Json(json!({
            "is_winning": false,
            "total_tai": 0,
            "tai_breakdown": [],
            "rule": { "has_flowers": round.ctx.has_flowers },
            "message": "尚未胡牌。",
        }))
        .into_response();
    };

    let breakdown: Vec<Value> = items
        .iter()
        .map(|item| json!({ "name": item.name, "tai": item.tai }))
        .collect();

    Json(json!({
        "is_winning": true,
        "total_tai": tai::total(&items),
        "tai_breakdown": breakdown,
        "rule": { "has_flowers": round.ctx.has_flowers },
        "message": "恭喜胡牌！",
    }))
    .into_response()
}

pub async fn analyze_discard(request: Request) -> Response {
    let round = match parse(&request.json::<Value>().unwrap_or(Value::Null)) {
        Ok(round) => round,
        Err(response) => return response,
    };

    let suggestions = discard::analyze_discard(&round.hand, &round.on_table, &round.ctx);
    let best = discard::best_discard(&suggestions).map(Tile::name);
    let suggestions: Vec<Value> = suggestions.iter().map(suggestion).collect();

    Json(json!({
        "rule": { "has_flowers": round.ctx.has_flowers },
        "suggestions": suggestions,
        "best_discard": best,
    }))
    .into_response()
}

fn suggestion(suggestion: &Suggestion) -> Value {
    let ting_tiles: Vec<Value> = suggestion
        .ting_tiles
        .iter()
        .map(|ting| json!({ "tile": ting.tile.name(), "remaining": ting.remaining }))
        .collect();

    json!({
        "discard": suggestion.discard.name(),
        "is_ting": suggestion.is_ting,
        "ting_tiles": ting_tiles,
        "total_remaining": suggestion.total_remaining,
        "estimated_tai_if_win": suggestion.estimated_tai_if_win,
        "description": suggestion.description,
    })
}

fn parse(body: &Value) -> Result<Round, Response> {
    let hand_names = strings(&body["hand"]).ok_or_else(|| invalid("hand 必須為牌名陣列。"))?;

    if hand_names.len() != HAND_SIZE {
        return Err(invalid("牌數不正確，台式麻將胡牌需為 17 張牌。"));
    }

    let hand = tiles(&hand_names)
        .and_then(|tiles| Counts::from_tiles(&tiles))
        .ok_or_else(|| invalid("手牌包含未知的牌，或同一張牌超過 4 張。"))?;

    let on_table = match body.get("discards_on_table") {
        None | Some(Value::Null) => Counts([0; 34]),
        Some(names) => strings(names)
            .and_then(|names| tiles(&names))
            .and_then(|tiles| Counts::from_tiles(&tiles))
            .ok_or_else(|| invalid("discards_on_table 包含未知的牌，或同一張牌超過 4 張。"))?,
    };

    let wind_of_round = wind(&body["wind_of_round"])
        .ok_or_else(|| invalid("wind_of_round 必須為 east、south、west、north 其中之一。"))?;
    let wind_of_seat = wind(&body["wind_of_seat"])
        .ok_or_else(|| invalid("wind_of_seat 必須為 east、south、west、north 其中之一。"))?;

    let has_flowers = match body.get("has_flowers") {
        None | Some(Value::Null) => false,
        Some(value) => value.as_bool().ok_or_else(|| invalid("has_flowers 必須為布林值。"))?,
    };

    let flower_names = match body.get("flowers") {
        None | Some(Value::Null) => Vec::new(),
        Some(names) => strings(names).ok_or_else(|| invalid("flowers 必須為花牌名稱陣列。"))?,
    };

    if !has_flowers && !flower_names.is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "error": "參數驗證失敗",
                "details": { "flowers": ["當 has_flowers 為 false 時，不可傳入 flowers。"] },
            })),
        )
            .into_response());
    }

    let flowers: Vec<Flower> = flower_names
        .iter()
        .map(|name| Flower::parse(name))
        .collect::<Option<_>>()
        .ok_or_else(|| invalid("flowers 包含未知的花牌。"))?;

    let underwater = match body["underwater"].as_str() {
        None => None,
        Some("sea_bed") => Some(Underwater::SeaBed),
        Some("river_bed") => Some(Underwater::RiverBed),
        Some(_) => return Err(invalid("underwater 必須為 sea_bed 或 river_bed。")),
    };

    Ok(Round {
        hand,
        on_table,
        ctx: TaiContext {
            wind_of_round,
            wind_of_seat,
            has_flowers,
            flowers,
            is_self_drawn: body["is_self_drawn"].as_bool().unwrap_or(false),
            underwater,
        },
    })
}

fn strings(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|item| item.as_str().map(str::to_string))
        .collect()
}

fn tiles(names: &[String]) -> Option<Vec<Tile>> {
    names.iter().map(|name| Tile::parse(name)).collect()
}

fn wind(value: &Value) -> Option<Wind> {
    Wind::parse(value.as_str()?)
}
