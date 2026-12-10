---
type: definition
kind: procedure
aliases: [CoT class, CoT complexity class]
summary: The non-uniform class of problems a constant-depth finite-precision decoder-only transformer solves with T(n) chain-of-thought steps, embedding size d(n), s(n) precision bits and e(n) exponent bits.
source: "[[li2024chain]]"
locator: "Definition 3.4"
about: ["[[Chain-of-thought expressivity]]"]
review: draft
---

Fix a finite vocabulary. For functions $T(n)$, $d(n)$, $s(n)$ and $e(n)$, the class $\mathsf{CoT}[T(n), d(n), s(n), e(n)]$ is the set of decision problems that some constant-depth decoder-only transformer solves with $T(n)$ steps of [[Chain of thought|chain of thought]], embedding size $d(n)$, $2s(n)$ bits of precision and $e(n)$ bits of exponent, where every arithmetic operation is rounded to the closest floating-point number after it is done (Definitions 3.1 to 3.3 of the source). Formally, the problem is in the class if there is an integer (the depth, fixed across input lengths) and functions $T'(n) = O(T(n))$, $d'(n) = O(d(n))$, $s'(n) = O(s(n))$, $e'(n) = O(e(n))$ (the source says "three functions" and then names four) such that for every input length $n$ a transformer of that depth with those resources outputs the answer on every input of length $n$ after $1 + T'(n)$ generated tokens. The class is non-uniform: the transformer may change with the input length. Writing $\mathsf{T}[d(n), s(n), e(n)]$ for the class with no chain of thought ($T(n) = 0$), the class is monotone in all four arguments, and $\mathsf{CoT}[T(n), d(n), s(n)]$ abbreviates the fixed-point case $e(n) = 0$.

```quote
Given a finite vocabulary ${\mathcal{V}}$ and four functions $T(n),d(n),s(n),e(n)$, informally, $\mathsf{CoT}[T(n),d(n),s(n),e(n)]$ is the family of problems solvable by a transformer with a constant depth, $s(n)$ bits of precision, $e(n)$ bits of exponent, embedding size $d(n)$ and $T(n)$ steps of CoT. [...] Note the above-defined complexity class $\mathsf{CoT}$ is non-uniform, that is, it allows a different program for every input size.
```

> [!notation]
> - $\mathsf{CoT}$ — the class of problems a constant-depth decoder-only transformer solves with the stated resources: [[CoT complexity class]] gives the class four arguments (the number of steps, the embedding size, the bits of precision and the bits of exponent), and [[merrill2024expressive]] gives it the number of decoding steps as its only argument.
> - $T(n)$ — the number of chain-of-thought steps allowed, as a function of the input length.
> - $s(n)$ — the number of precision bits of the floating-point representation.
> - $e(n)$ — the number of exponent bits; $e(n) = 0$ is fixed point.
> - $\mathsf{T}$ — the class $\mathsf{CoT}[0, d(n), s(n), e(n)]$ of problems a constant-depth transformer solves without chain of thought.
> - $\mathsf{SIZE}$ — the class of problems solvable by boolean circuits of the stated number of gates on inputs of length $n$.
> - $\mathsf{P}/\mathsf{poly}$ — the class of problems solvable by families of polynomial-size boolean circuits; $\mathsf{P}$ is the class of problems solvable by a deterministic Turing machine in polynomial time.
> - $\mathsf{poly}$ — at most polynomial growth in the input length.
> - $\mathsf{TC}$ — the class of problems solvable by constant-depth polynomial-size boolean circuits with majority gates; $\mathsf{TC}^{0}$ is the class at depth constant in the input length.
> - $\mathsf{NC}$ — the class of problems solvable by constant-depth polynomial-size boolean circuits of fan-in two; $\mathsf{NC}^{1}$ allows logarithmic depth.
> - $\mathsf{AC}$ — the class of problems solvable by constant-depth polynomial-size boolean circuits with unbounded fan-in and no majority gates.

## Remarks

- The definition measures the resources of one forward pass architecture: depth is a constant independent of the input length, and the chain of thought is what grows. This is the opposite convention from [[merrill2024expressive]], where the transformer is a decoder-only model of any fixed size and the number of steps is the only resource that varies; the two classes play the same role in their papers.
- Because the class is non-uniform, its equalities and inclusions are statements about families of transformers, one per input length, not about a single trained model; the source discusses the contrast with uniform classes in its Appendix G.
- Rounding after every operation is what separates the constant-precision bounds of [[li2024chain]] from the $\mathsf{TC}^{0}$ bounds of earlier work, which round once at the end; the source shows the difference matters for iterated addition (Section 3.3).