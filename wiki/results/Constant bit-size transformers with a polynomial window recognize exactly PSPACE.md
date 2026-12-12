---
type: result
summary: "A transformer of constant bit size with a context window of s(n) tokens recognizes exactly the problems decidable in space s(n); a polynomial window recognizes exactly PSPACE."
rigor: proved
kind: theorem
provenance: published
source: "[[liwang2025constantbitsize]]"
locator: "Theorem 1, with Theorems 3 and 4"
assumes: ["[[Transformer of constant bit size]]", "[[Intermediate decoding steps]]"]
uses: ["[[Context window length]]"]
independent-of: [data, target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Turing completeness of transformers]]"]
review: draft
---

Let $s(n) \geq n$ be a non-decreasing function of the input length, and let `WINDOW[s(n)]` be the class of decision problems that a constant bit-size transformer with a [[Context window length|context window]] of $O(s(n))$ tokens solves, emitting arbitrarily many intermediate tokens before answering. Then

$$\mathsf{WINDOW}[s(n)] = \mathsf{SPACE}[s(n)],$$

the class of decision problems a single-tape Turing machine solves with $O(s(n))$ tape cells (Theorem 1). In particular, with a window that grows polynomially in the input length the class is exactly `\mathsf{PSPACE}`. The upper bound is Theorem 3: a Turing machine that simulates the transformer keeps a buffer of the $s(n)$ most recent tokens and works in $O(s(n))$ space. The lower bound is [[A constant bit-size transformer simulates any Turing machine]]: a machine that uses $s(n)$ space becomes, through a Post machine, a queue of that size, and the queue is the window. Previous Turing-completeness constructions made the window scale with the time of the computation; here it scales only with the space, and the two can differ by a square: every multi-tape machine running in time $t(n)$ is simulated in space $O(\sqrt{t(n)\log t(n)})$, so some problems solvable in $O(s(n))$ space need $\tilde\Omega(s(n)^2)$ time.

```quote
For any non-decreasing function $s(n)\geq n$, we have $\mathsf{WINDOW}[s(n)]=\mathsf{SPACE}[s(n)]$. In particular, $\mathsf{WINDOW}[\mathsf{poly}(n)]=\mathsf{PSPACE}$.
```

> [!notation]
> - $s(n)$ — the space bound: the number of tape cells the simulated Turing machine uses on inputs of length `n`, and the order of the transformer's context window that simulates it; the wiki reserves $n$ for the number of training examples, so the input length is written `n` here.
> - $\mathsf{WINDOW}$ — the class of decision problems a constant bit-size transformer with the stated context window solves, as in `WINDOW[s(n)]`; [[Context window length]] defines the window.
> - $\mathsf{SPACE}$ — the class of languages decidable by a Turing machine within the space bound given as its argument, as in `SPACE(s(n))`.

## Proof

Theorem 1 of [[liwang2025constantbitsize]], the combination of its Theorem 3 (Section 3, the simulation of the transformer by a space-bounded Turing machine) and its Theorem 4 (the simulation of a space-bounded Turing machine by a constant bit-size transformer with a window of that size, through a Post machine).

## Remarks

- The characterization is an equality of classes, on both sides: the window gives exactly the space, no more and no less. It holds for decision problems, with the answer read out after arbitrarily many intermediate tokens.
- The polynomial-window case says that a constant bit-size transformer whose window grows polynomially in the input length recognizes exactly the problems solvable in polynomial space — game-tree search, model checking and the other `\mathsf{PSPACE}`-complete problems are named in the source as examples whose space is polynomial while their time is conjectured superpolynomial (Section 1.1).
- The lower-bound side inherits the idealizations of [[A constant bit-size transformer simulates any Turing machine]]: hardmax attention, one layer, one head, and a nonstandard relative positional encoding that depends on the space bound.
- The source reads Remark 2 of itself as a formal justification for lengthening the context window instead of growing the parameter count, but states that learnability is open (Section 4).
