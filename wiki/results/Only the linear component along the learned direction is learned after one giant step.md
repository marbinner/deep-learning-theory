---
type: result
summary: After one giant first-layer gradient step in the proportional regime, only the linear part of the target in the subspace orthogonal to the learned direction can be learned.
rigor: proved
kind: corollary
provenance: published
source: "[[dandi2023how]]"
locator: "Corollary 11"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Sample size and width of the same order as the input dimension]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]", "[[Multi-index teacher with a finite number of directions]]", "[[Symmetric uniform initialization of a two-layer network]]", "[[Smooth centered activation with nonzero linear Hermite coefficient]]", "[[One full-batch gradient step then ridge regression on a fresh batch]]", "[[Bounded second-layer minimizer]]"]
quantity: ["[[Population risk]]"]
uses: ["[[Conditional Gaussian equivalence after one giant first-layer gradient step]]"]
about: ["[[Gaussian equivalence after feature learning]]", "[[Learning the last hidden direction]]"]
review: draft
---

Under the assumptions of [[Conditional Gaussian equivalence after one giant first-layer gradient step]], the proportional case with both exponents equal to one of [[Conjecture on the limiting test error after learning a subspace of a multi-index target]] holds. Informally, the features in the subspace orthogonal to the learned direction map to a linear model, so the part of the target in that subspace is learned no better than by a kernel method; only its linear component can be learned after one giant step.

```quote
#### Corollary 11 .

Conjecture 3.5 holds for $\kappa_{1}=\kappa_{2}=1$.

Informally, as for the random features model, features in the subspace orthogonal to $\bm{v}$ map to a linear model, and therefore only the linear part of $f^{\star}$ can be learned in this subspace.
```

## Remarks

- The source says the result corresponds to the case of its conjectured lower bound with both exponents equal to one (Conjecture 3.5) and is proved through the conditional Gaussian equivalence theorem [[Conditional Gaussian equivalence after one giant first-layer gradient step]].
- The source writes the width as $p$; this note writes $m$.
- On [[Learning the last hidden direction]]: the open problem asks how recovering one direction changes the sample threshold for recovering the next; this result bounds what the one giant step recovers — in the proportional regime on an isotropic Gaussian multi-index target with a finite number of orthonormal directions, after the learned direction the features in the subspace orthogonal to it map to a linear model, so only the linear component of the target there is learned, no better than by a kernel method. A reader on the open problem needs it as a proved limit of what the single-step protocol's recovery of the learned direction buys for the rest of the target.
