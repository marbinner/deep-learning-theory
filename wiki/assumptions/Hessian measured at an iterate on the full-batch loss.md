---
type: assumption
summary: The Hessian is that of the loss averaged over the whole training set, at an iterate of a run and not at a point chosen for the measurement.
axis: trajectory
source: "[[ghorbani2019investigation]]"
locator: "Section 1.3"
review: draft
---

The spectrum is that of the Hessian of the loss averaged over the whole training set, at an iterate $\theta_t$ of a run.

```quote
The full-batch loss is defined as $\mathcal{L}(\theta)\equiv\frac{1}{N}\sum_{i=1}^{N}\mathcal{L}_{i}(\theta)$ where $N$ is the number of batches.[...] Note that our Hessians are all “full-batch” Hessians (i.e., they are computed using the entire dataset). When there is no confusion, we represent $\nabla^{2}\mathcal{L}(\hat{\theta}_{t})$ with $H\in\mathbb{R}^{n\times n}$.
```

> [!notation]
> - $N$ — in the source's notation, the number of batches that the training set is divided into.

## Remarks

- Nothing here says how far the run has come. The same operator differs at initialization, in mid-training and at the end, as [[Negative eigenvalues remain at the end of training, far smaller than the outliers]] and [[Batch normalisation keeps the Hessian free of large outliers]] report.
- A Hessian of the loss of one example, or of a mini-batch, is a different operator. The papers on this subject measure the full-batch one, because the estimators of the spectrum take one deterministic matrix.
- The condition restricts what is assumed of the run, not how it is run. Which optimizer produced the iterate is a condition on the algorithm: [[A classifying network trained by stochastic gradient descent with momentum]].