---
type: assumption
summary: On a bounded neighbourhood of the position, the sampled gradient of AdamW has a finite moment of order 2q for some exponent q between one and two, which permits unbounded gradients but excludes noise with no finite variance.
axis: algorithm
source: "[[wang2026residence]]"
locator: "Section 3.1, Assumption 1 (M3)"
review: draft
---

On a bounded open position set $V$, the sampled gradient $g(x, \xi)$ of the training objective at parameter $x$ with an independent draw $\xi$ has a finite moment of order $2q$ at every parameter of $V$, for a fixed exponent $q$ with $1 < q \le 2$:

$$\sup_{x \in V} \mathbb{E}\, \lVert g(x, \xi) \rVert^{2q} < \infty .$$

The bound permits unbounded gradients — a draw may be arbitrarily large — but it excludes noise with no finite second moment: at the smallest allowed exponent the moment is the variance, and the exponent may not go below one.

```quote
- (M3)

Moment bound. With $\|\cdot\|$
denoting the Euclidean norm, there exists $p\in(1,2]$ such that

$$\sup_{x\in V}\mathbb{E}\|g(x,\xi)\|^{2p}<\infty.$$

This bound permits unbounded gradients but excludes infinite-variance
noise.
```

> [!notation]
> - $g(x, \xi)$ — the sampled gradient at parameter $x$ with the draw $\xi$: its expectation over $\xi$ is the gradient of the training objective at $x$.
> - $V$ — the bounded open position set on which the condition holds; the source states the global version of the condition on every ball of $\mathbb{R}^d$ instead (Assumption 1′ (M3′)).
> - $\xi$ — a draw from the fixed sampling law: one independent sample of the gradient at every step.
> - $q$ — the moment exponent: the order of the moment, halved, that is bounded. The source writes it `p`; the wiki's `p` is the number of trainable parameters, so the exponent carries a different letter here.

## Remarks

- The source states this as part (M3) of its Assumption 1, which also requires local regularity of the objective and independent draws; this note keeps only the moment condition.
- [[Bounded moment of the gradient noise]] bounds the moment of the noise around the full gradient; this condition bounds the moment of the sampled gradient itself, which for an unbiased estimator is the weaker quantity to control but a stronger condition when the gradient does not vanish. Neither implies the other in general: a large gradient with small noise meets this one and not the other.
- The exponent is fixed once and for all in the source's theorems, and the residence windows and failure probabilities are written in terms of it: the exponent of the residence bound and the sharpness example both vary with it.
- The condition is on the gradient estimate and so on the algorithm: it fixes how noisy the estimate is, not the objective.