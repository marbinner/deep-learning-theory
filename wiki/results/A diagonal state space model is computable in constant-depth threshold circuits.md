---
type: result
summary: "Every log-precision state space model with a diagonal transition matrix whose entries are computed from the input is computed by a log-space-uniform constant-depth threshold circuit."
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2024illusion]]"
locator: "Theorem 4.4 and Corollary 4.5"
assumes: ["[[State space model layer]]", "[[Diagonal state space model]]", "[[Bounded-precision state]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Expressivity of state space models]]", "[[Memory for selective recall]]"]
review: draft
---

Let a [[state space model layer]] be given whose gate is a diagonal matrix at every position, whose entries and whose increment, output and skip maps are computed from the input by maps that a log-space-uniform constant-depth threshold circuit computes, and whose values are held to [[bounded-precision state|logarithmic precision]]. Then for every input length there is a log-space-uniform family of constant-depth threshold circuits of polynomial size that computes the convolutional form of the layer on that input. The S6 layer used by Mamba is an instance of the condition.

```quote
Let $M$ be a log-precision generalized linear SSM where for $1\leq i\leq n$:
[...]
the transition matrix $\bar{\mathbf{A}}_{i}$ is diagonal, denoted $\diag(\bar{\mathbf{a}}_{i})$ where $\bar{\mathbf{a}}_{i}\in\mathbb{R}^{d}$;
[...]
Then there exists an $\mathsf{L}$-uniform $\mathsf{TC}^{0}$ circuit family that computes $M$'s convolutional form.
```

## Proof

In the source, Theorem 4.4. The product of diagonal matrices is the diagonal matrix of the products of their entries, so it reduces to scalar products, which are in log-space-uniform constant-depth threshold circuits (Lemma A.5). The second condition of Lemma 4.1 is assumed. Corollary 4.5 checks the conditions for S6: its transition is the exponential of a fixed diagonal matrix scaled by the input-dependent step, and, in the proof of that corollary, the set of diagonal matrices is closed under scalar multiplication and matrix exponentiation, so the transition is diagonal; the second condition of Theorem 4.4 for S6 is proved in Appendix B, where Proposition B.1 places the four maps of the layer in the class.

## Remarks

- The source proves the same containment when the transitions are simultaneously diagonalizable by one fixed matrix, not only diagonal (Theorem 4.6).
- The condition allows the gate to depend on the input, which the non-gated condition forbids; the S6 layer used by Mamba satisfies it (Corollary 4.5).
- As for the non-gated theorem, the containment is for the convolutional form and is an upper bound at every length. The consequence for state tracking is [[No state space model with the S4 or S6 architecture solves the word problem for S5|the word problem bound]].
