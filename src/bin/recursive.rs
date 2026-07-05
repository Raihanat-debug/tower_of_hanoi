use std::io;

fn hanoi(
    n: u32,
    from: u32,
    to: u32,
    aux: u32,
    moves: &mut Vec<(u32, u32)>,
) {
    if n == 0 {
        return;
    }

    hanoi(n - 1, from, aux, to, moves);

    moves.push((from, to));

    hanoi(n - 1, aux, to, from, moves);
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let n: u32 = input.trim().parse().unwrap();

    let mut moves = Vec::new();

    hanoi(n, 1, 3, 2, &mut moves);

    println!("{}", moves.len());

    for (from, to) in moves {
        println!("{} {}", from, to);
    }
}