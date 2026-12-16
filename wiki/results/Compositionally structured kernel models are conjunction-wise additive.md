---
type: result
summary: A kernel model with a compositionally structured representation predicts a sum of functions of only the subsets of components for which some training input agrees with the test input.
rigor: proved
kind: theorem
provenance: published
source: "[[lippl2024when]]"
locator: "Theorem 4.2"
assumes: ["[[Compositionally structured kernel representation]]"]
independent-of: [target, initialization, objective, algorithm, regime]
shows: []
excludes: []
uses: []
models: []
architectures: []
about: ["[[Compositional generalization]]"]
review: draft
---

For any kernel model whose input representation is compositionally structured, the model's response on an input representing a tuple of components can be written as a sum of conjunction-wise functions over the subsets of components for which some training input agrees with that tuple on all components in the subset. On a test input whose full combination was never seen in training, only the partial conjunctions that were observed contribute; with two components, such an input is predicted component-wise additively. The source calls this computation conjunction-wise additivity. It restricts the tasks the model can solve: for example, kernel models with compositionally structured representations cannot solve transitive equivalence, which is not conjunction-wise additive.

```quote
For any kernel model $f$ with a compositionally structured representation, we can find conjunction-wise functions $f_{J}:\prod_{c\in J}Z_{c}\to\mathbb{R}$, where $J\subseteq\{1,\dotsc,C\}$, such that for any input $x\in\mathbb{R}^{d}$ representing components $z\in Z$, the model response is given by

$$\textstyle f(x)=\sum_{J\in\text{Conj}(z|Z^{\text{train}})}f_{J}(z_{J}),\quad z_{J}:=(z_{c})_{c\in J}.$$
```

## Proof

Proved in Appendix A.4 of [[lippl2024when]] by expanding the kernel model in the basis of the compositionally structured representation.

## Remarks

- The theorem states a restriction on the test-time behavior of the learned model, not only on its architecture: the source notes that such models can fit arbitrary training data while their test predictions remain conjunction-wise additive.
- The companion failures modes of the source are the memorization leak on symbolic addition (Proposition 5.1), where the test prediction is distorted by a proportional factor whenever conjunction salience is nonzero, and a shortcut bias on context dependence. Experiments with ConvNets, ResNets and Vision Transformers on MNIST and CIFAR-10 find their behavior well described by conjunction-wise additive functions (Section 6).
