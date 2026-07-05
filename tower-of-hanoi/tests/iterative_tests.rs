use tower_of_hanoi::iterative::solve_iterative;

#[test]
fn iterative_three_disks_has_7_moves() {
    let moves = solve_iterative(3);
    assert_eq!(moves.len(), 7);
}
