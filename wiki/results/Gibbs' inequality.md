---
type: result
summary: The Kullback-Leibler divergence of one distribution from another is never negative, and it is zero exactly when the two distributions are equal.
rigor: proved
kind: theorem
provenance: published
source: "[[chodrow2017divergence]]"
locator: "Theorem 2"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Kullback-Leibler divergence]]"]
uses: ["[[Kullback-Leibler divergence]]"]
about: ["[[Information theory basics]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

For all probability distributions $\mu$ and $\nu$ on a finite set $\mathcal{A}$,

$$\operatorname{KL}(\mu \Vert \nu) \ge 0 ,$$

with equality if and only if $\mu = \nu$.

```quote
#### Theorem 2 (Gibbs’ Inequality) . For all $p,q\in\mathcal{P}^{\mathcal{X}}$, it holds that $d(p,q)\geq 0$, with equality iff $p=q$. In words, you can never have “negative surprise,” and you are only unsurprised if you what you observed is exactly what you expected.
```

## Proof

In the source, by Lagrange multipliers. For a fixed $\mu$, the problem of minimizing $\operatorname{KL}(\mu \Vert \nu)$ over distributions $\nu$ has the unique solution $\nu = \mu$, where the divergence is zero; the gradient of the divergence in $\nu$ is $-\mu \oslash \nu$, and the only stationary point under the constraint that $\nu$ sums to one is $\nu = \mu$.

## Remarks

- The divergence is not a distance: it is not symmetric and does not satisfy the triangle inequality, as the source notes after the theorem.
- The inequality is what makes [[Mutual information]] nonnegative, since the mutual information is the divergence of the product of the marginals from the joint distribution.
- The source states it for distributions on a finite alphabet (its Theorem 2); in its Section 2 it remarks that the divergence is also well defined, and nonnegative, for continuous distributions that satisfy certain regularity conditions.
