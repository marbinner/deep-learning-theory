---
type: result
kind: theorem
rigor: proved
provenance: published
source: "[[ramsauer2021hopfield]]"
locator: "Theorem 1"
summary: The softmax update of a modern Hopfield network always settles, in the sense that its energy decreases to the energy of a fixed point.
assumes: ["[[Modern Hopfield network]]"]
independent-of: [data, target, objective, initialization, regime]
about: ["[[Hopfield network]]"]
models: ["[[Hopfield network]]"]
review: draft
---

Let a [[Modern Hopfield network|modern Hopfield network]] iterate $q^{t+1} = \sum_{\mu=1}^{P} a_\mu \omega_\mu$ with $a = \operatorname{softmax}(\beta\, \omega_1^\top q^t, \dots, \beta\, \omega_P^\top q^t)$ from any state $q^0$. The iteration converges globally: the energy $E(q^t)$ tends to $E(q^\star)$ as $t \to \infty$, where $q^\star$ is a fixed point of the update.

```quote
The update rule Eq. (3) converges globally: For $\bm{\xi}^{t+1}=f(\bm{\xi}^{t})$, the energy $\mathrm{E}(\bm{\xi}^{t})\to\mathrm{E}(\bm{\xi}^{*})$ for $t\to\infty$ and a fixed point $\bm{\xi}^{*}$.
```

> [!notation]
> - $q^\star$ — a fixed point of the update that the iteration of the state reaches.

## Proof

In [[ramsauer2021hopfield]], Theorem 1 and its proof: the update is the concave-convex procedure (CCCP) for the energy of the modern Hopfield network, which is the sum of the convex quadratic term $\tfrac{1}{2} q^\top q$ and the concave term $-\operatorname{lse}(\beta, \cdot)$. The global convergence theorem of Yuille and Rangarajan (2002), Theorem 2, then gives that the energy decreases to the energy of a fixed point. The source notes that this guarantees convergence of the energy and not of the iterates themselves; its Theorem 2 strengthens the conclusion to a stationary point with $\lVert q^{t+1} - q^t \rVert \to 0$.

## Remarks

- The theorem says that the energy converges, not that the iterates do, and it does not say that the limit is one of the stored patterns. The fixed point may be a pattern, a metastable state that averages a subset of patterns, or the global average of all of them; the source calls these three kinds of energy minimum and analyses each in its appendix.
- No condition on the patterns, the number of patterns or the dimension enters: the statement holds for any finite set of patterns in $\mathbb{R}^d$ and any $\beta > 0$. What the fixed point is does depend on them, and [[One update of a modern Hopfield network retrieves a well-separated pattern with exponentially small error]] bounds the case of a well-separated pattern.
- The theorem is about one update rule. Other variants, such as a polynomial interaction or a different normalization, are not covered.
