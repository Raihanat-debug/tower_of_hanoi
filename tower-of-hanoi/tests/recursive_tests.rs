use tower_of_hanoi::recursive::solve_recursive;

#[test]
fn recursive_three_disks_has_7_moves() {
    let moves = solve_recursive(3);
    assert_eq!(moves.len(), 7);
}
