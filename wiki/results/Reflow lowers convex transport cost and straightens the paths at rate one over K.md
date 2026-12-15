---
type: result
summary: One round of rectification lowers every convex transport cost of the coupling, and K rounds leave a step whose straightness and crossing term together are at most the mean squared endpoint distance over K.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2022rectified]]"
locator: "Theorem 3.5"
about: ["[[Flow matching]]", "[[Choice of coupling in flow matching]]"]
assumes: ["[[A rectifiable coupling]]"]
independent-of: [target, initialization, algorithm, regime]
models: []
architectures: []
review: draft
---

Let $x_0$ and $x_1$ be a rectifiable coupling of the two endpoint distributions, $q_t = t x_1 + (1-t) x_0$ its linear interpolation, $z$ its rectified flow as in [[A rectifiable coupling]], and $(z_0, z_1)$ its rectified coupling. Then for every convex function $c$,

$$\mathbb{E}\big[c(z_1 - z_0)\big] \le \mathbb{E}\big[c(x_1 - x_0)\big],$$

so one round of rectification lowers every convex transport cost at once, without targeting any one of them. Applying the round again to the rectified coupling and so on $K$ times, with $z^k$ the coupling of the $k$-th round, the straightness $\mathsf{S}$ of the flow of each round and the crossing term $\mathsf{V}$ of the coupling before it satisfy

$$\sum_{k=0}^{K} \mathsf{S}(z^{k+1}) + \mathsf{V}(z^k) \le \mathbb{E}\big[\lVert x_1 - x_0 \rVert^2\big],$$

where $\mathsf{S}$ measures how much the velocity of a path varies along it and $\mathsf{V}$ the variance of the endpoint direction around its conditional mean along the interpolation. When the mean squared endpoint distance is finite, $\mathbb{E}\lVert x_1 - x_0 \rVert^2 < +\infty$, the minimum over the first $K$ rounds of the two together is then of order $1/K$: rectification straightens the flow, at a rate that counts rounds and not samples. The introduction states a weaker form of the same result, with the straightness alone and no crossing term, $\min_{k \le K} \mathsf{S}(z^k) \le \mathbb{E}\lVert x_1 - x_0 \rVert^2 / K$.

```quote
Assume $(X_{0},X_{1})$ is rectifiable and $(Z_{0},Z_{1})=\mathtt{Rectify}((X_{0},X_{1}))$. Then for any convex function $c\colon\mathbb{R}^{d}\to\mathbb{R}$, we have $$\mathbb{E}[c(Z_{1}-Z_{0})]\leq\mathbb{E}[c(X_{1}-X_{0})].$$ [...] [Theorem 3.7] Let ${\boldsymbol{Z}}^{k}$ be the $k$-th rectified flow induced from $(X_{0},X_{1})$. Then $$\min_{k\in\{0\cdots K\}}S({\boldsymbol{Z}}^{k})\leq\frac{\mathbb{E}[\left\lVert X_{1}-X_{0}\right\rVert^{2}]}{K}.$$
```

> [!notation]
> - $c$ — a convex cost function of the displacement between the two endpoints of a coupling: what a transport cost is computed from.
> - $\mathsf{S}$ — the straightness of a flow: the mean squared difference between its velocity along a path and the straight line from its start to its end, integrated over time. It is zero exactly when the paths are straight with constant speed.
> - $\mathsf{V}$ — the crossing term of a coupling: the integral over time of the mean squared difference between the endpoint direction $x_1 - x_0$ and its mean given the point of the interpolation, which is zero exactly when the paths of the interpolation do not cross.
> - $z^k$ — the coupling of the endpoints after $k$ rounds of rectification, each round applied to the coupling of the one before.

## Proof

The source proves Theorem 3.5 in Section 3.2 with two applications of Jensen's inequality: the rectified coupling is the integral of the expected velocity along the flow, convexity gives the first inequality, the two processes have the same marginals at each time (Theorem 3.3) which moves the field from the flow to the interpolation, and the second inequality is convexity again, with the tower property closing it. Theorem 3.7 follows by taking the cost $c(w) = \lVert w \rVert^2$ in that proof, which turns the drop in cost at each round into the sum $\mathsf{S} + \mathsf{V}$, and summing over the rounds: the costs decrease, so the sum of the drops is at most the first cost.

## Remarks

- The rate counts rounds of rectification. Each round is fitted to pairs that the round before it generated, so the pairs of a later round carry the error of the model of the earlier one; the theorem bounds the straightness of the exact flow of each round and says nothing about a network fitted to it from a finite sample.
- Lower convex transport cost does not mean optimal for a given cost. The source shows that a coupling optimal for a strictly convex cost is straight, and that on the line straight and optimal coincide, but in dimension two and more a straight coupling need not be optimal for the cost one cares about, since the costs do not share one optimal coupling there.
- The bound is on the minimum over the first $K$ rounds, not on the last one. The source's own remark after Theorem 3.7 is that it is not recommended to apply too many reflow steps, as it may accumulate estimation error on the velocity field of the first coupling; it does not say that a later round can be worse than an earlier one.