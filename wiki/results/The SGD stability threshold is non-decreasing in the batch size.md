---
type: result
summary: The mean square stability threshold of stochastic gradient descent at an interpolating minimum never decreases when the batch size grows, so a smaller batch can only make the minimum less stable.
rigor: proved
kind: proposition
provenance: published
source: "[[mulayoff2024exact]]"
locator: "Proposition 6"
assumes: ["[[Interpolating minimum (definition)]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: ["data", "target", "architecture", "initialization", "regime"]
quantity: ["[[Mean square stability threshold of stochastic gradient descent]]"]
uses: ["[[Mean square stability threshold of stochastic gradient descent]]"]
about: ["[[Linear stability of minima under SGD]]"]
review: draft
---

Let $\theta^\star$ be an [[Interpolating minimum (definition)|interpolating minimum]] of the training objective on $n$ examples, and let [[Stochastic gradient descent (definition)|stochastic gradient descent]] use batches of $B$ distinct examples. The [[Mean square stability threshold of stochastic gradient descent|mean square stability threshold]] $\eta^\star_{\mathrm{var}}$ is a non-decreasing function of $B$.

```quote
Assume that ${\boldsymbol{\theta}}^{*}$ is a twice differentiable interpolating minimum. Then $\eta^{*}_{\mathrm{var}}$ is a non-decreasing function of $B$.
```

## Proof

In the source, Appendix D. The threshold is written as $2/\lambda_{\max}(C^{+}D)$, with $C$ independent of $B$ and $D$ a convex combination of the full-batch matrix $H \otimes H$ and the single-example matrix $\frac{1}{n}\sum_i H_i \otimes H_i$, whose weight $\rho = (n-B)/(B(n-1))$ decreases with $B$; the source shows that the largest eigenvalue of $C^{+}D$ cannot increase when a larger weight is put on the first matrix.

## Remarks

- The statement is about the threshold, not about the sharpness of the minima that a run reaches. The source adds that smaller batches leading to lower sharpness, as reported in experiments it cites, is consistent with the monotonicity, and that the monotonicity explains why reducing the batch can only impair stability. It does not prove that a run at a smaller batch reaches a flatter minimum.
- For $B = n$ the threshold is the gradient-descent one, $2/\lambda_{\max}(H)$; monotonicity therefore says that every mini-batch threshold lies at or below the full-batch one, and that the gap shrinks as the batch grows.
- The result holds for every set of per-sample Hessians, so it names no data, target, architecture or initialization.