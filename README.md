# COMP 590 Assignment 7 — Collatz Sequence
 - Sarathy Selvam (PID: 730770538)
 - Lakshin Ganesha (PID: 730757493)
 - Sushant Potu (PID: 730768373)
## Discussion Question

**"Your collatz_length function calls itself potentially hundreds of times for a single input. What happens to the call stack each time it recurses? Is there a risk here that would not exist if you had used a loop instead? Does Rust do anything to help with this?"**

Each recursive call to `collatz_length` adds a new stack frame to the call stack. For `collatz_length(27)`, this means 112 stack frames are allocated before any of them can be freed. A loop would reuse a single stack frame, so there is no stack growth at all.

The risk that we have here is a stack overflow. If a Collatz sequence were long enough (tens of thousands of steps or more), the recursive version could exhaust the default thread stack size (typically 8MB). A loop based version would never have this problem because it uses constant stack space.

Rust does not guarantee tail call optimization(which we can call TCO). Unlike languages such as Haskell or Scheme, where the compiler is required or expected to optimize tail calls into jumps, Rust's compiler (which uses LLVM) might perform perform TCO as an optimization in release builds, but it is not guaranteed by the language specification. This is a deliberate tradeoff that we found, that Rust prioritizes predictable stack traces for debugging and maintains compatibility with C calling conventions, which makes guaranteed TCO difficult to implement.

In practice, `collatz_length` as written is not tail-recursive anyway, the `1 + collatz_length(...)` expression means the addition must happen after the recursive call returns so even a compiler that performs TCO could not optimize it. To make it tail-recursive, you would need an accumulator parameter. The `longest_collatz_helper` function, by contrast, is tail-recursive since its recursive calls are the last operation so a complier that is smart enouch could theoretically optimize them. 

For this assignment, the recursion depths involved (up to ~525 for `collatz_length`, and up to 1,000,000 for `longest_collatz_helper`) are within safe limits for typical stack sizes, so stack overflow is unlikely, especially for `collatz_length`. However, `longest_collatz_helper` recurses up to 1,000,000 times which could be a concern without TCO. Rust handles this in release mode because LLVM typically optimizes tail calls when compiling with optimizations enabled.
