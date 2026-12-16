---
type: paper
title: "Chain of Thought Empowers Transformers to Solve Inherently Serial Problems"
authors: [Zhiyuan Li, Hong Liu, Denny Zhou, Tengyu Ma]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2402.12875"
summary: Defines the non-uniform class of problems a constant-depth finite-precision decoder-only transformer solves with T(n) chain-of-thought steps, shows constant-bit transformers are confined to AC0, and polynomial steps give P/poly.
review: draft
---

## What it shows

- Models a decoder-only transformer with floating-point arithmetic rounded after every operation (Definitions 3.1 to 3.3), and defines the non-uniform class `CoT[T(n), d(n), s(n), e(n)]` of problems solvable by a constant-depth transformer with `T(n)` chain-of-thought steps, embedding size `d(n)`, `s(n)` bits of precision and `e(n)` bits of exponent (Definition 3.4); the class `T[d(n), s(n), e(n)]` is the class without chain of thought.
- Theorem 3.1: with constant bits of precision and of exponent, the class without chain of thought and the class with logarithmic steps are both contained in `AC0`, a tighter bound than the `TC0` bound known for log-precision transformers; the proof reads rounded iterated addition as an automaton and applies the Khron–Rhodes decomposition (Theorem C.2). Theorem 3.2: with no exponent bits (fixed point) and log precision, the `TC0` bound survives correct rounding.
- Theorem 3.3: `SIZE[T(n)]` is contained in `CoT[T(n), log n, 1]`, and in particular `P/poly = CoT[poly(n), log n, 1]`: one chain-of-thought step simulates one gate of the circuit, writing the gate value as the next input token, which resets the effective depth. Corollary 3.4: every regular language belongs to `CoT[n, log n, 1]`.
- Theorem 3.5: assuming `TC0` is a strict subset of `NC1`, the word problem of the permutation group $S_5$ is in `CoT[n, log n, 1]` but not in `T[poly(n), log n]`, a concrete regular language that constant-depth log-precision transformers solve only with chain of thought.
- Theorems 3.7 and 3.8: with `poly(n)` embedding size, `T(n)` steps of chain of thought give exactly circuits of size `1 + T(n)` with `TC0` (log precision) or `AC0` (constant precision) oracle gates. Theorem 3.9: for each fixed $k$, widening the embedding from `log n` to `poly(n)` strictly enlarges what $n^{k}$ steps solve, and with polynomially many steps the paper notes (after Theorem 3.8) that polynomial embedding adds nothing beyond `log n` embedding.
- Experiments on modular addition, permutation composition in $S_5$, iterated squaring and the circuit value problem, training transformers from scratch with fresh synthetic data in three settings (base, chain of thought, hint): for the three problems that are conjectured to need serial computation, chain of thought beats hint and base by a large margin, especially at low depth, while modular addition, which is in `TC0`, does not need it. The chain-of-thought evaluation measures the probability of predicting every token of a given chain, a lower bound on the ideal autoregressive metric.

## Limits

The class `CoT` is non-uniform: a different transformer per input length, as the paper notes against the uniform classes of earlier work. The upper bounds assume the transformer rounds after every arithmetic operation and ignores layer normalization in the main text (Section F.1 discusses its extension); the `AC0` bound is for constant exponent bits, and whether constant-depth log-precision transformers with log exponent bits sit in `TC0` is left open. The separations are conditional on standard hardness assumptions (`TC0` a strict subset of `NC1`, `TC0` a strict subset of `P/poly`). The experiments train small transformers on synthetic tasks; the iterated-squaring problem does not exactly satisfy the technical conditions of its hardness assumption, as the paper states. The paper does not discuss learnability; the caveat that its lower bounds do not imply that transformers can learn to use intermediate steps effectively is the companion paper's own (Section 5 of [[merrill2024expressive]]), not a statement of this one.

## What it is cited for here

- The complexity class of chain of thought by steps, precision and embedding, the circuit-simulation construction, and the empirical gain on serial tasks.