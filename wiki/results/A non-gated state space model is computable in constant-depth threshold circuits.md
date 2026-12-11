---
type: result
summary: "Every log-precision state space model whose gate, increment, output and skip maps are fixed is computed by a log-space-uniform constant-depth threshold circuit."
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2024illusion]]"
locator: "Theorem 4.2 and Corollary 4.3"
assumes: ["[[State space model layer]]", "[[Non-gated state space model]]", "[[Bounded-precision state]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Expressivity of state space models]]"]
review: draft
---

Let a [[state space model layer]] be given whose gate, increment, output map and skip map do not depend on the position, and so is [[non-gated state space model|non-gated]], and let its values be held to [[bounded-precision state|logarithmic precision]]. Then for every input length there is a log-space-uniform family of constant-depth threshold circuits of polynomial size that computes the convolutional form of the layer on that input, and a stack of such layers is computed by such a family. S4 is an instance of the condition.

```quote
Let $M$ be a log-precision generalized linear SSM such that, for any $i$,
[...]
Then there exists an $\mathsf{L}$-uniform $\mathsf{TC}^{0}$ circuit family that computes $M$'s convolutional form.
```

## Proof

In the source, Theorem 4.2, from Lemma 4.1. The product of transition matrices over an interval is a power of one fixed matrix, and matrix powering over log-precision floats is in log-space-uniform constant-depth threshold circuits (Lemma A.8, extending Mereghetti and Palano 2000). The input, output and skip matrices are constants, so the circuits that compute them are trivial, and iterated addition places the rest of the layer in the class. Corollary 4.3 instantiates the theorem for S4.

## Remarks

- The containment is for the convolutional form of the layer, under the assumption that it computes the same function as the recurrent form; over floating point the two are not guaranteed to agree (Section 2.1, footnote 3).
- The result is an upper bound on what the model can compute, at every sequence length. It does not say that the circuit is small in practice, only that its depth does not grow with the input length.
- The consequence for state tracking is [[No state space model with the S4 or S6 architecture solves the word problem for S5|the word problem bound]].
