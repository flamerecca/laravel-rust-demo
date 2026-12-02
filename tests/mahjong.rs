use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn hand() -> Value {
    json!([
        "1w", "2w", "3w", "4w", "5w", "6w", "7t", "8t", "9t", "2s", "2s", "2s", "east", "east", "east", "red", "red"
    ])
}

#[laravel::test]
async fn a_winning_hand_with_flowers_is_scored(app: Application) {
    app.post("/api/mahjong/v6/check-winning")
        .json(json!({
            "hand": hand(),
            "wind_of_round": "east",
            "wind_of_seat": "east",
            "has_flowers": true,
            "flowers": ["plum", "orchid"],
        }))
        .await
        .assert_ok()
        .assert_json_path("is_winning", true)
        .assert_json_path("rule.has_flowers", true)
        .assert_json_path("message", "恭喜胡牌！")
        .assert_json_fragment(json!({ "name": "莊家", "tai": 1 }))
        .assert_json_fragment(json!({ "name": "雙風(東)", "tai": 2 }));
}

#[laravel::test]
async fn without_flowers_the_breakdown_has_none(app: Application) {
    app.post("/api/mahjong/v6/check-winning")
        .json(json!({ "hand": hand(), "wind_of_round": "east", "wind_of_seat": "south", "has_flowers": false }))
        .await
        .assert_ok()
        .assert_json_path("rule.has_flowers", false)
        .assert_json_path_where("tai_breakdown", |items: Vec<Value>| {
            items.iter().all(|item| !item["name"].as_str().unwrap().contains('花'))
        });
}

#[laravel::test]
async fn has_flowers_defaults_to_false(app: Application) {
    app.post("/api/mahjong/v6/check-winning")
        .json(json!({ "hand": hand(), "wind_of_round": "east", "wind_of_seat": "south" }))
        .await
        .assert_ok()
        .assert_json_path("rule.has_flowers", false);

    app.post("/api/mahjong/v6/check-winning")
        .json(json!({ "hand": hand(), "wind_of_round": "east", "wind_of_seat": "south", "flowers": ["plum"] }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn flowers_conflicting_with_the_rule_are_rejected(app: Application) {
    app.post("/api/mahjong/v6/check-winning")
        .json(json!({
            "hand": hand(),
            "wind_of_round": "south",
            "wind_of_seat": "west",
            "has_flowers": false,
            "flowers": ["plum"],
        }))
        .await
        .assert_unprocessable()
        .assert_json(json!({
            "error": "參數驗證失敗",
            "details": { "flowers": ["當 has_flowers 為 false 時，不可傳入 flowers。"] },
        }));
}

#[laravel::test]
async fn a_hand_that_does_not_win_scores_nothing(app: Application) {
    let mut tiles = hand();
    tiles[16] = json!("9w");

    app.post("/api/mahjong/v6/check-winning")
        .json(json!({ "hand": tiles, "wind_of_round": "east", "wind_of_seat": "south" }))
        .await
        .assert_ok()
        .assert_json_path("is_winning", false)
        .assert_json_path("total_tai", 0);
}

#[laravel::test]
async fn bad_tiles_are_rejected_without_a_crash(app: Application) {
    let sixteen: Vec<Value> = hand().as_array().unwrap()[..16].to_vec();
    let fifth = json!([
        "1w", "1w", "1w", "1w", "1w", "2w", "3w", "4w", "5w", "6w", "7w", "8w", "9w", "east", "east", "red", "red"
    ]);
    let unknown = json!([
        "1w", "2w", "3w", "4w", "5w", "6w", "7t", "8t", "9t", "2s", "2s", "2s", "east", "east", "east", "red", "flower"
    ]);

    app.post("/api/mahjong/v6/check-winning")
        .json(json!({ "hand": sixteen, "wind_of_round": "east", "wind_of_seat": "east" }))
        .await
        .assert_unprocessable()
        .assert_json(json!({ "error": "牌數不正確，台式麻將胡牌需為 17 張牌。" }));

    for tiles in [fifth, unknown] {
        app.post("/api/mahjong/v6/check-winning")
            .json(json!({ "hand": tiles, "wind_of_round": "east", "wind_of_seat": "east" }))
            .await
            .assert_unprocessable();
    }

    app.post("/api/mahjong/v6/check-winning")
        .json(json!({ "hand": hand(), "wind_of_round": "up", "wind_of_seat": "east" }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn discard_analysis_counts_what_is_left(app: Application) {
    app.post("/api/mahjong/v6/analyze-discard")
        .json(json!({
            "hand": ["4w", "5w", "1t", "2t", "3t", "4s", "5s", "6s", "east", "east", "east", "south", "south", "south", "west", "west", "west"],
            "discards_on_table": ["3w", "3w", "3w", "1w", "2w"],
            "wind_of_round": "south",
            "wind_of_seat": "west",
        }))
        .await
        .assert_ok()
        .assert_json_path("rule.has_flowers", false)
        .assert_json_path_where("best_discard", |tile: String| ["east", "south", "west"].contains(&tile.as_str()))
        .assert_json_path("suggestions.0.total_remaining", 5)
        .assert_json_path("suggestions.0.ting_tiles.0", json!({ "tile": "3w", "remaining": 1 }));
}

#[laravel::test]
async fn discard_analysis_rejects_conflicting_flowers(app: Application) {
    app.post("/api/mahjong/v6/analyze-discard")
        .json(json!({ "hand": hand(), "wind_of_round": "east", "wind_of_seat": "east", "has_flowers": false, "flowers": ["plum"] }))
        .await
        .assert_unprocessable();
}
