---
type: result
summary: If every class-conditional moment tensor up to order N equals its unconditional counterpart, no degree-N polynomial predictor improves on the best constant predictor for a convex loss.
rigor: proved
kind: theorem
provenance: published
source: "[[quirke2025slowing]]"
locator: "Theorem 2.2"
assumes: ["[[Representation with finite first moment]]", "[[One-hot concept labels with positive class probability]]", "[[Degree-N polynomial predictor]]", "[[A convex loss]]"]
independent-of: [initialization, algorithm, regime]
about: ["[[Concept erasure]]"]
review: draft
---

Let $x$ have a finite first moment and $z \in \{0,1\}^k$ be one-hot concept labels with every class of positive probability. Fix a degree $N$, and suppose that for each class $z$ and each order $n \in \{1,\dots,N\}$ the class-conditional moment tensor $\mathbb{E}[x_{i_1}\cdots x_{i_n} \mid z]$ equals the unconditional moment tensor $\mathbb{E}[x_{i_1}\cdots x_{i_n}]$. Then for every loss convex in the predictor, the best constant predictor cannot be improved upon by any [[Degree-N polynomial predictor]] of degree at most $N$.

```quote
Suppose $\color[rgb]{0,0,0}\mathcal{L}$ is convex in $\eta(\boldsymbol{x})$. Then if for each class $\boldsymbol{z}\in\mathcal{Z}$ and each order $n\in 1\ldots N$, the tensor of class-conditional moments $\mathbb{E}\big[\mathrm{X}_{i_{1}}\ldots\mathrm{X}_{i_{n}}|\mathrm{Z}=\boldsymbol{z}\big]$ is equal to the unconditional moment tensor $\mathbb{E}\big[\mathrm{X}_{i_{1}}\ldots\mathrm{X}_{i_{n}}\big]$, the trivially attainable loss cannot be improved upon.
```

## Proof

The source proves it in Appendix A.1 by applying Jensen's inequality conditional on the class to the convex loss composed with the polynomial predictor. The conditional expectation of each monomial $x_{i_1}\cdots x_{i_n}$ is its class-conditional moment, which by hypothesis equals its unconditional value, so the lower bound is the loss of a constant predictor; since the best constant predictor is the trivially attainable loss, no polynomial predictor does better.

## Remarks

- The result generalizes the first part of [[Linear guardedness is equivalent to equal class-conditional means]] from degree-one predictors to polynomial predictors of degree $N$, and the companion Theorem 2.3 of the source gives the converse for a class of losses with bounded partial derivatives that never vanish off-category and do not depend on the category.
- The bound is against the class of polynomial predictors of degree at most $N$; it does not guard against predictors that use higher-order moments or other nonlinear functions, as the source discusses in its empirical results.
