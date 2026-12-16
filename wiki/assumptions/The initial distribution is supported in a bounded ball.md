---
type: assumption
summary: The initial parameters, or the distribution from which they are drawn, lie in a ball around the origin whose radius exceeds the confinement radius of the random losses.
axis: initialization
source: "[[li2022uniform]]"
locator: "Section 3, before Theorem 1"
review: draft
---

Let $\rho>0$ be the confinement radius of [[Confining random losses]]. There is a radius $r>\rho$ such that the initial parameters satisfy $\lVert\theta_0\rVert\le r$ almost surely; equivalently, the law of $\theta_0$ is supported in the ball of radius $r$ around the origin.

```quote
Now, we fix $R>L$ mentioned in Lemma 1 and consider the initial distribution/law of $X_{0}$ that is supported in $B(0,R)$.
```

> [!notation]
> - $\rho$ — the confinement radius of [[Confining random losses]].
> - $r$ — the radius of the ball containing the initial parameters; it satisfies $r>\rho$.

## Remarks

- The source writes the radius as `R`, the confinement radius as `L`, and the initial law as the law of `X_0`; the wiki writes $r$, $\rho$ and $\theta_0$, because $R$ is the risk, $L$ is the depth of a network and $X$ is the matrix of inputs.
- [[li2022uniform]] uses the condition $R>L$ for the initial distribution in Theorem 1; Proposition 2 states its bound for an initial point chosen from $B(0,R)$ for some $R>0$, and a point in the ball is the special case of a point mass.
