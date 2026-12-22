---
type: assumption
summary: "The label is a noisy sum of centred squares of orthogonal projections of the input, whose weights fall as a power of the rank, and the number of projections grows as a power of the input dimension below one."
axis: target
source: "[[benarous2025learning]]"
locator: "Eq. (2.1), Section 2.1; Theorem 1"
models: ["[[Multi-index models]]"]
review: draft
---

The label is $y = f^\star(x)$ plus independent sub-Gaussian noise of mean zero, with

$$f^\star(x) = \frac1Z \sum_{k=1}^{P} k^{-\gamma} \bigl( (x^\top w_k^\star)^2 - 1 \bigr), \qquad Z = \Bigl( \sum_{k=1}^{P} k^{-2\gamma} \Bigr)^{1/2},$$

for orthonormal directions $w_1^\star, \dots, w_P^\star \in \mathbb{R}^d$ and an exponent $\gamma \ge 0$. The number of directions $P$ grows as a power of $d$ between zero and one.

```quote
The contributions of these vectors are determined by the unknown second-layer coefficients $\lambda_{1}>\lambda_{2}>\dots>\lambda_{r}>0$ with a power-law decay $\lambda_{j}\asymp j^{-\alpha}$ for $\alpha\geq 0$
```

> [!notation]
> - $P$ — the number of directions of the teacher. Here $P$ counts directions, not parameters.
> - $\gamma$ — the exponent with which the weights of the directions fall.
> - $Z$ — the constant that normalizes the weights.
> - $w_k^\star$ — the $k$-th direction of the teacher, a unit vector.

## Remarks

- For $\gamma > 1/2$ the constant $Z$ stays bounded, and a fixed number of directions carries most of the target. For $\gamma < 1/2$ it grows as $P^{1/2 - \gamma}$, and the weight is spread over all directions.
- Orthogonal directions are no restriction. Any quadratic form can be written in this way by its eigenvectors, as long as its eigenvalues are positive (Remark 1 of the source).
- The square has information exponent two. [[Even function of information exponent above two summed over orthonormal directions with weights]] excludes this case.
- The source writes the number of directions as `r`, the exponent as `\alpha` and the weights as `\lambda_j`.
