# Benchmark – Tower of Hanoi

## Objective

Solve the Tower of Hanoi puzzle while minimizing the number of moves.

Two implementations are compared:

1. Recursive Algorithm
2. Iterative Algorithm

---

## Algorithm 1 – Recursive

The recursive solution repeatedly moves the top n−1 disks to the auxiliary peg, moves the largest disk, and then moves the n−1 disks onto the destination peg.

### Complexity

| Operation | Complexity |
|-----------|------------|
| Time | O(2ⁿ) |
| Space | O(n) |

### Advantages

- Very short and easy to understand.
- Closely matches the mathematical definition.

### Disadvantages

- Uses recursive function calls.
- Stack depth increases with n.

---

## Algorithm 2 – Iterative

The iterative solution simulates recursion using an explicit stack instead of the program call stack.

### Complexity

| Operation | Complexity |
|-----------|------------|
| Time | O(2ⁿ) |
| Space | O(n) |

### Advantages

- Avoids recursive function calls.
- Better control over memory usage.

### Disadvantages

- Longer and more complex implementation.
- Less intuitive than the recursive solution.

---

## Comparison

| Feature | Recursive | Iterative |
|---------|-----------|-----------|
| Time Complexity | O(2ⁿ) | O(2ⁿ) |
| Space Complexity | O(n) | O(n) |
| Easy to Understand | Yes | Moderate |
| Uses Call Stack | Yes | No |

---

## Conclusion

Both implementations produce the minimum number of moves and have the same theoretical time and space complexity.

The recursive implementation is shorter and easier to understand, while the iterative implementation avoids recursion by explicitly managing the execution stack.