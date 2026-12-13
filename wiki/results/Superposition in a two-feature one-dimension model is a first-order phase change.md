---
type: result
summary: In the two-feature one-dimension ReLU output model, the optimal way to use the dimension changes discontinuously as feature importance and sparsity vary, with a jump in the derivative of the optimal loss.
rigor: proved
kind: proposition
provenance: published
source: "[[elhage2022superposition]]"
locator: "Superposition as a Phase Change"
assumes: ["[[Sparse independent features]]"]
uses: ["[[Superposition (definition)]]"]
about: ["[[Superposition]]"]
review: draft
---

Consider the tied ReLU output model $\hat x = \varphi(E^\top E x - \nu)$, the source writing it $\text{ReLU}(W^\top W x - b)$, with $N = 2$ features and $m = 1$ dimension, trained on [[sparse independent features]]. There are three natural ways to use the single dimension:

- ignore the second feature, $E = (1, 0)$;
- ignore the first feature, $E = (0, 1)$;
- store both features in superposition in an antipodal pair, $E = (1, -1)$, with a bias.

For each configuration the expected loss is a closed-form function of the importance of the second feature and of the sparsity. As these vary, the minimizing configuration changes discontinuously: the crossover between the closed-form losses makes the derivative of the optimal loss jump. The paper calls this a first-order phase change.

> [!notation]
> - $\nu$ — the output bias vector of the model.

```quote
But most interestingly, there appears to be a real phase change, observed in both the empirical and theoretical diagrams! The optimal weight configuration discontinuously changes in magnitude and superposition. (In the theoretical model, we can analytically confirm that there's a first-order phase change: there's crossover between the functions, causing a discontinuity in the derivative of the optimal loss.)
```

## Proof

In the source, in the theoretical toy model of "Superposition as a Phase Change": the paper computes the closed-form loss for each of the three configurations and compares them as the importance and sparsity vary. The closed forms are in the notebook linked from that section. The crossover is visible as a discontinuity in the derivative of the minimum loss.

## Remarks

The paper uses "phase change" in the generalized sense of a discontinuous change, not in the sense of a discontinuity that appears only in the limit of infinite system size. The proof concerns the two-feature one-dimension toy model; the phase diagram for models with more features and dimensions is measured empirically.
