---
type: result
summary: If the batch size is multiplied by a factor, scaling the learning rate by the square root of that factor keeps the covariance of the weight update fixed, when the per-example gradients do not depend on the batch.
rigor: heuristic
provenance: published
source: "[[hoffer2017train]]"
locator: "Section 4, Equations (5) to (7)"
about: ["[[Batch size and learning rate scaling]]"]
assumes: ["[[Stochastic gradient descent (definition)]]", "[[The batch is much smaller than the training set]]", "[[The per-sample gradient does not depend on the batch]]"]
independent-of: [data, target, initialization, objective]
review: draft
---

If the batch size $B$ is multiplied by $c$ and the learning rate by $\sqrt{c}$, the covariance of one weight update stays the same, when each per-example gradient does not depend on the batch it is drawn with and $B \ll n$. The source derives that this covariance is $\eta^2 Q / B$, with $Q$ the average outer product of the per-example gradients over the training set, and concludes that it is held fixed by $\eta \propto \sqrt{B}$.

```quote
In appendix section A, we show that the covariance matrix of the parameters update step $\Delta\mathbf{w}$ is, $$\mathrm{cov}\left(\Delta\mathbf{w},\Delta\mathbf{w}\right){\approx}\frac{\eta^{2}}{M}\left(\frac{1}{N}\sum_{n=1}^{N}\mathbf{g}_{n}\mathbf{g}_{n}^{\top}\right)$$ (6) in the case of uniform sampling of the mini-batch indices (with or without replacement), when $M\ll N$. Therefore, a simple way to make sure that the covariance matrix stays the same for all mini-batch sizes is to choose $$\eta\propto\sqrt{M}\,,$$ (7) i.e., we should increase the learning rate by the square root of the mini-batch size.
```

> [!notation]
> - $Q$ — the average outer product of the per-example gradients over the training set.
> - $q_i$ — the gradient of the loss on training example $i$.
> - $c$ — the factor by which the batch size is multiplied.

## Derivation

The update of [[Stochastic gradient descent (definition)|SGD]] moves the parameters by $-\eta \hat{g}$, where $\hat{g}$ is the average of the gradients of $B$ examples drawn uniformly. Its covariance is $\eta^2$ times the covariance of $\hat{g}$, and that covariance is the covariance of one per-example gradient divided by $B$; with $Q$ the average outer product over the training set, the covariance of the update is $\eta^2 Q / B$. Holding it fixed while $B$ is multiplied by $c$ therefore requires $\eta^2$ to be multiplied by $c$, that is $\eta \propto \sqrt{B}$. The source derives the same expression in its Appendix A, assuming that the per-sample gradient does not depend on the batch and ignoring batch normalization (Section 4).

## Remarks

- The source notes that this also increases the mean step, but that the mean is typically orders of magnitude below the standard deviation, so the effect is negligible (Section 4).
- The rule is not the one the source uses to close the generalization gap: the paper trains proportionally longer at the large batch size, and the square-root rule is its account of how to keep the statistics of the weight increments of the small batch (Section 4).
- [[goyal2017accurate]] report that the square-root rule — a learning rate of $0.1 \cdot \sqrt{32}$ for a minibatch of 8k on ImageNet — works poorly in their experiments (Section 5.3). The two papers measure different things: the covariance of the update, and the final validation error.
- The source says the rule was suggested before, to keep the variance of the gradient estimate constant, but that the linear rule was preferred in that earlier work for its empirical results (Section 4).
