---
type: result
summary: "If a layer is smooth, unchanged under permutations of its units and has zero gradient in a unit at zero weights, its output at small weights is a sum over units of one quadratic form, up to third order."
rigor: proved
kind: theorem
provenance: published
source: "[[ziyin2026neural]]"
locator: "Theorem 1; proof in Appendix A.3"
assumes: ["[[Layer invariant under permutations of its units with zero gradient at zero weights]]"]
uses: ["[[Neural quadratic form]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Symmetries of the loss landscape]]", "[[Closure of training on a small state]]"]
review: draft
---

Let a layer with scalar output and units $w_1, \dots, w_m \in \mathbb{R}^q$ be [[Layer invariant under permutations of its units with zero gradient at zero weights|three times continuously differentiable, unchanged under permutations of its units, and of zero gradient in a unit whose weights are zero]]. Then there is a symmetric matrix $A(x) \in \mathbb{R}^{q \times q}$ that depends on the input alone with

$$f(x;\theta) = f(x;0) + \sum_{j=1}^{m} w_j^\top A(x) \, w_j + O\bigl( \lVert \theta \rVert^3 \bigr) \qquad \text{as } \theta \to 0 .$$

At second order the layer is a [[neural quadratic form]], with the same matrix for every unit.

```quote
Assume $f_{x}$ satisfies the permutation symmetry and the ZGZ conditions. Then, $$f_{x}(W)=f_{x}(0)+\sum_{i=1}^{d}\mathrm{Tr}[w_{i}w_{i}^{\top}A(x)]+O(\|W\|^{3}),$$ (2)

where $A(x)\in\mathbb{R}^{p\times p}$ is a symmetric matrix dependent only on $x$, and $f_{x}(0)$ is the model evaluated at $W=0$.
```

## Proof

Appendix A.3 of the source, by a Taylor expansion at zero. The gradient condition removes the linear term and the second derivatives that mix two units. The permutation symmetry makes the second derivatives of all units equal, and $A(x)$ is half of them.

## Remarks

- For a hidden layer of a perceptron without biases and with $\varphi(0) = 0$, the quadratic form of a unit is the product of its output weight, $\varphi'(0)$ and the projection of the input on its input weights: that of a linear network. The source also works out $A(x)$ for convolutions, attention and mixtures of experts (its Section 3).
- The error is that of the function at fixed small weights. The theorem gives no bound on the error along a training run, in which weights grow, and the source reports that the approximation fails for a large initialization (Limitations, item 1). In teacher-student runs from very small weights, network and form agree for about the first 100 of 2,000 steps (its Appendix C, Figure 6).
- Without the condition on the gradient, two more terms remain at second order: one linear and one quadratic in the sum of the units (Theorem 12 in Appendix B.1). This is why the general [[neural quadratic form]] has them.
- For a layer with several outputs the same holds for each output (Corollary 1 in Appendix B.2).
