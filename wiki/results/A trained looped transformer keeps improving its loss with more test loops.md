---
type: result
summary: A linear looped transformer trained on in-context linear regression with only 2 or 5 loops keeps lowering its loss when evaluated with many more loops, for both in-distribution and shifted-covariance prompts.
rigor: empirical
provenance: published
source: "[[gatmiry2024looped]]"
locator: "Section 5.3, Figure 3"
assumes: ["[[Prompts from a linear function class]]", "[[Squared loss]]", "[[Looped transformer (definition)]]"]
unreported: [initialization, algorithm]
shows: []
models: ["[[Linear regression]]"]
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

A linear looped transformer trained on in-context linear regression with only 2 or 5 loops continues to decrease its squared loss when evaluated with arbitrarily many more loops than it was trained with. The improvement appears both on in-distribution prompts with isotropic Gaussian inputs and on out-of-distribution prompts whose input covariance differs from the training covariance (Section 5.3, Figure 3). The source reads this as evidence that the trained model learns a good iterative algorithm.

```quote
Interestingly, for looped models trained with just 2 (or 5) loops, evaluating them with arbitrarily large number of loops during test time continues to decrease the loss even further for ID and OOD data.
```

## Method

The experiments use the in-context linear regression setup of Section 3.2: a weight vector is drawn from a Gaussian, prompt inputs are drawn from a Gaussian, labels are noiseless linear values, and the loss is the expected squared error on the query label. Training uses identity input covariance and a single attention layer looped a small number of times; out-of-distribution evaluation changes the input covariance while keeping the linear target (Section 5.3). Dimensions are $d=10$, and the training setup follows the codebase of Ahn et al. (2023) (Section 5). The loss is plotted against the number of evaluation loops for models trained with 2 or 5 loops, for both in-distribution and shifted-covariance prompts (Figure 3).

## Remarks

- The paper's theory gives a complementary account: for the linear looped transformer on Gaussian prompts, the global minimizer of the population squared loss implements as many steps of preconditioned gradient descent as the model has loops, with a preconditioner close to the inverse population covariance, and gradient flow converges to it under a gradient-dominance condition (Theorems 3.2 and 3.3, Section 3.7).
- The experimental section does not report the optimizer, learning rate or initialization, and inherits its experimental setup from Ahn et al. (2023) (Section 5); the source notes that proving convergence for small in-context sample counts remains open (Section 5.2).
- The out-of-distribution check varies only the input covariance; it is not a test on a different task family.
