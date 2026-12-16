---
type: result
summary: "Assuming TC0 differs from NC1, no log-precision state space model with the S4 or S6 architecture solves the word problem for the symmetric group on five elements."
rigor: proved
kind: corollary
provenance: published
source: "[[merrill2024illusion]]"
locator: "Corollary 4.7"
assumes: ["[[State space model layer]]", "[[Bounded-precision state]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Expressivity of state space models]]", "[[Memory for selective recall]]"]
review: draft
---

Let a [[state space model layer]] be held to [[bounded-precision state|logarithmic precision]]. If the class of constant-depth threshold circuits differs from the class of logarithmic-depth circuits, then no state space model with the S4 architecture, whose maps do not depend on the position, and no model with the S6 architecture, whose gate is diagonal, recognizes the word problem for the symmetric group on five elements. The word problem is this: given a sequence of permutations of five objects, output their product. The same holds for every other problem that is hard for the larger class.

```quote
Assuming $\mathsf{TC}^{0}\neq\mathsf{NC}^{1}$, no log-precision SSM with the S4 or S6 architecture can solve the word problem for $S_{5}$ or any other $\mathsf{NC}^{1}$-hard problem.
```

## Proof

In the source, Corollary 4.7. Theorems 4.2 and 4.4 place both architectures in log-space-uniform constant-depth threshold circuits, and the word problem for a finite non-solvable group is complete for logarithmic-depth circuits under constant-depth reductions (Barrington 1989, as the source cites it). If the two classes differ, the word problem is outside the smaller one.

## Remarks

- The separation is conditional: whether the two classes differ is not known. The result is a proof that the models cannot solve the problem only under that widely held conjecture.
- The source reads the word problem as the core of state tracking, and reduces the word problem to tracking chess moves in source–target notation (Proposition 3.3 and Corollary 3.4); it also names evaluating code and tracking entities in a narrative (Section 3.2).
- The bound is asymptotic in the input length and holds for every depth that does not grow with it. A model whose depth grows with the length is not covered.
- The paper's experiments agree: S4, Mamba and transformers need a depth that grows with the sequence length on the word problem of the alternating group on five elements, while a one-layer RNN does not (Section 6).
