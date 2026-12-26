/**
 * <https://github.com/pstephenwille/go-game-org-ai/issues/25>
 */
#[test]
#[ignore = "the rule for a close Game is not decided"]
fn a_close_game_is_won_by_little() {
    assert!(go_game_engine::is_close_game(1.5));
}
