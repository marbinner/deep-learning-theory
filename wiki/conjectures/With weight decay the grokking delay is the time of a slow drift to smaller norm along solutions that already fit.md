---
type: conjecture
summary: With a small weight decay a network first fits as it would without it, then drifts to smaller norm along the solutions that fit, and generalizes only during this slow drift.
status: open
provenance: published
source: "[[boursier2025theoretical]]"
locator: "Abstract; Sections 1 and 4"
assumes: ["[[Weight decay (definition)]]"]
explains: ["[[Grokking]]"]
about: ["[[Grokking]]"]
review: draft
---

Train a network with a small [[Weight decay (definition)|weight decay]] $\lambda$, at each step on the whole training set or on a uniformly drawn batch. It first follows the path it would take without weight decay and fits the training set, in a time that does not depend on $\lambda$. Then it drifts slowly towards smaller norm along the solutions that fit. If the first solution generalizes poorly, as often after a large initialization, the test loss improves only during the drift. The delay is then of order $1/\lambda$ in the time of gradient flow. In steps it is of order $1/(\eta\lambda)$ times the logarithm of the ratio of the squared norms at the two ends of the drift. This is one route to grokking with weight decay.

```quote
During the initial fast phase, the trajectory follows the unregularised gradient flow and converges to a manifold of critical points of $F$. Then, at time of order $1/\lambda$, the trajectory enters a slow drift phase and follows a Riemannian gradient flow minimising the $\ell_{2}$-norm of the parameters. [...] We argue that this generalisation jump can be attributed to the slow norm reduction induced by weight decay, as explained by our analysis.
```

## Remarks

- Two papers are merged here. The two phases and the order $1/\lambda$ are from [[boursier2025theoretical]], for gradient flow on the whole training loss. The learning rate and the logarithm are from the delay law of [[khanh2026norm]], for discrete steps. Under [[AdamW]] that paper bounds the rate at which the squared norm contracts from below by $\eta\lambda$ and fits $1.41\,\eta\lambda$ (Remark 3.4). [[khanh2026firstpassage]] fits about $0.5\,\eta\lambda$ with a plain exponential and about $1.1\,\eta\lambda$ when the level at which the norm settles is fitted too (Section 5 and Appendix K). The order is the claim, not the constant.
- Strength. The source proves the two phases in the limit of vanishing weight decay, under assumptions that exclude the classification losses whose minimizers are at infinity. It does not prove that the test loss improves: it says that its result is about optimization only and offers the drift as an explanation. This wiki states the claim as one sufficient route, not as a necessary one.
- The condition on the batches is this wiki's. [[kotte2026order]] (Section 5.1 and Appendix J) trains on streams sorted by difficulty. At the step at which the shuffled runs generalize, the norm is 52.0 in these and 47.1 and 48.0 in the runs sorted over the whole training, which have not generalized. Most of the runs that never generalize there do not fit the whole training set either (Section 5.6), so they miss the first step of this account as well.
- What would speak against it: with weight decay and uniform batches, a delay that does not grow in proportion to $1/\lambda$ for small $\lambda$, or a network that fits, generalizes poorly, drifts to much smaller norm as described, and never improves. Grokking without weight decay, or with a norm that does not fall, shows that there are other routes and does not speak against this one.
- The norm may not be the slowest part. In [[khanh2026firstpassage]] (Section 5 and Appendix J) it contracts about four times faster than the direction of the weights settles, and the authors call the delay limited by the direction.
- [[Grokking comes from a weight norm that starts too high and has to fall to a critical value|The strong form of this account]] holds that the norm has to fall to a critical value. This note does not say so.
- [[Grokking arises when a network first fits in the lazy regime and leaves it late|The lazy account]] can act together with this one: a lazy start says why the first solution generalizes poorly, and the drift says what ends that phase when weight decay is present. The source describes weight decay as a factor that triggers or accelerates the passage from the lazy to the rich regime.
- The source argues that the drop of the test loss is not sudden: plateau and drop both last a time of order $1/\lambda$, and the drop looks abrupt on a logarithmic axis of time (Section 4).
