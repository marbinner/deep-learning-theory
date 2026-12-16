---
type: result
summary: With unconstrained dictionary width, an optimal sparse dictionary can place one atom per datapoint, and the narrowest globally optimal dictionary is set by the number of rays from the optimal bias.
rigor: proved
kind: theorem
provenance: published
source: "[[dorrell2026optimality]]"
locator: "Section 7, ray-clustering and the wide convex limit; Appendix F"
assumes: ["[[Nonnegative sparse dictionary learning with an L1 penalty]]", "[[Dictionary width is unconstrained]]"]
independent-of: [data, target, architecture, initialization, algorithm]
shows: ["[[Feature splitting]]"]
review: draft
---

Consider [[Nonnegative sparse dictionary learning with an L1 penalty|nonnegative L1-penalized dictionary learning]] with unit-norm atoms and [[Dictionary width is unconstrained|unconstrained dictionary width]]. In the wide convex limit there exists a globally optimal dictionary with one atom per datapoint. The width of the narrowest globally minimal dictionary is governed by the penalty strength $\lambda$, the optimal bias $\mu$, and the number of rays from $\mu$ needed to hit every datapoint farther than $\lambda$ from $\mu$. In the limit $\lambda \to 0$, $\mu$ is the geometric median of the data, and when $\lambda=0$ the number of those rays determines the narrowest global minimum; at finite $\lambda$, a locally optimal representation whose reconstruction residual at every datapoint has norm at most $\lambda$ is globally optimal, and datapoints within distance $\lambda$ of $\mu$ are encoded with the zero vector. The source concludes that feature splitting continues indefinitely as dictionary size increases.

```quote
In the wide convex limit there exists a globally optimal one-dictionary-atom-per-datapoint solution (Bach et al., 2008). [...] When $\lambda=0$ the number of rays required to hit every datapoint from ${\bm{b}}$ then determines the width of the narrowest global minima. [...] If a locally optimal representation passes this test, it is a globally optimal solution, since it can be padded to with sufficient dead neurons to make the problem convex.
```

> [!notation]
> - $\mu$ — the optimal bias of the dictionary learning problem, the point minimizing the Huber-like loss of equation (111) of the source.

## Proof

The source derives the result in its Section 7 and Appendix F ("Wide-Dictionary Setting"). In the wide-dictionary limit the problem becomes convex in the code similarity matrix; a representation activating at most one atom per datapoint has optimal atom aligned with the centered datapoint, optimal nonzero coefficient $\max(\lVert \bar x_i - \mu \rVert - \lambda, 0)$, and any solution whose residual norms are at most $\lambda$ passes the second-order condition and can be padded with dead atoms to make the problem convex.

## Remarks

The source notes that the wide-dictionary limit is not a realistic description of trained sparse autoencoders, since checking membership of the completely positive cone is NP-hard and the convex reformulation is a theoretical tool. The result explains how dictionary size itself can drive progressively finer splitting of data into rays even when the generative model has one feature direction per concept, but it does not predict what a trained finite-width amortized encoder will learn. It also shows that much narrower dictionaries can attain a global minimum when datapoints share rays from the bias or lie within the $\lambda$-ball.
