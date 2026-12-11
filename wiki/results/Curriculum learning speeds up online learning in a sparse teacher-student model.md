---
type: result
summary: In a sparse one-layer teacher-student model trained online in the high-dimensional limit, a curriculum of easy examples first reaches a higher test accuracy than no curriculum, but the final accuracy differs little.
rigor: heuristic
provenance: published
source: "[[saglietti2022analytical]]"
locator: "Section 3"
assumes: ["[[One-layer teacher-student model]]", "[[Sparse teacher]]", "[[Difficulty-dependent irrelevant input variance]]", "[[Initialization optimized for each curriculum protocol]]", "[[One-pass SGD]]", "[[Proportional asymptotics]]", "[[Squared loss]]", "[[L2 regularization (definition)]]"]
about: ["[[Curriculum learning]]"]
models: ["[[Teacher-student setup]]"]
review: draft
---

Let the data and the labels follow a [[One-layer teacher-student model|one-layer teacher-student model]] with a [[Sparse teacher|sparse teacher]] and [[Difficulty-dependent irrelevant input variance|difficulty-dependent irrelevant input variance]], and train the student, whose activation is the sigmoidal function $\operatorname{erf}(\cdot/\sqrt{2})$, by [[One-pass SGD|one-pass stochastic gradient descent]] on the [[Squared loss|squared loss]] with an [[L2 regularization (definition)|L2 penalty]]. Take the [[Proportional asymptotics|high-dimensional limit]] in which the number of samples and the input dimension grow together with their ratio fixed, and optimize the learning rate, the penalty and the initialization separately for each protocol. Then, in the setting of Figure 1c, with equal numbers of easy and hard examples, a curriculum that presents the easy examples first reaches a higher test accuracy throughout training than no curriculum, and an anti-curriculum that presents the hard examples first is worst. The advantage is mainly a speed-up: the paper reports that the final accuracy differs little between the three protocols.

```quote
Optimising final test accuracy separately for each curriculum strategy, we find that curriculum learning is the optimal strategy, followed by baseline (no-curriculum) and lastly anti-curriculum. [...] To summarise our findings in this online learning setting, curriculum mainly offers a dynamical advantage: it speeds up learning but has minimal impact on asymptotic performance.
```

> [!notation]
> - $\operatorname{erf}$ — the error function, the sigmoidal activation of the student.

## Derivation

In the source, Sections 2 and 3: the model is solved in the limit of large input dimension by tracking the order parameters, the squared norms of the relevant and irrelevant parts of the student weights and the overlap between the student and the teacher. The paper derives the evolution of these order parameters for the curriculum, anti-curriculum and shuffled protocols, and reads the test accuracy off them.

## Remarks

- The paper reports that the benefit depends on the sparsity of the teacher and on the fraction of easy examples, and that non-sparse tasks do not benefit (Section 3).
- The ordering above is the result for an equal split of easy and hard examples with the optimal parameters. In the phase diagram over the sizes of the two partitions, the paper reports a region where the anti-curriculum is the best strategy (Section 3, Figure 2).
- The analysis optimizes the initialization for each protocol, so the result does not say that a curriculum helps from a fixed initialization. The paper reports that with a large initialization norm the anti-curriculum can be best (Section 3, Figure 3).
- The result is an analytical prediction from the high-dimensional limit, not a finite-size theorem; the paper compares it with simulations (Section 3, Figures 1–2).
