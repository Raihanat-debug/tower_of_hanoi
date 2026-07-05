use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let n: u32 = input.trim().parse().unwrap();

    let mut moves = Vec::new();

    let mut stack = Vec::new();

    stack.push((n, 1u32, 3u32, 2u32, false));

    while let Some((disks, from, to, aux, processed)) = stack.pop() {
        if disks == 0 {
            continue;
        }

        if processed {
            moves.push((from, to));
        } else {
            stack.push((disks - 1, aux, to, from, false));
            stack.push((disks, from, to, aux, true));
            stack.push((disks - 1, from, aux, to, false));
        }
    }

    println!("{}", moves.len());

    for (from, to) in moves {
        println!("{} {}", from, to);
    }
}