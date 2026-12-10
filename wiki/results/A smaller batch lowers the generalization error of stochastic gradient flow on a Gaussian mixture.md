---
type: result
summary: In a single-layer network trained by stochastic gradient flow on a two-cluster Gaussian mixture, a smaller batch lowers the generalization error at long times and shifts its early-stopping minimum to larger times.
rigor: empirical
provenance: published
source: "[[mignacco2020dynamical]]"
locator: "Section 5, Figure 1"
models: ["[[Gaussian mixture classification]]"]
assumes: ["[[Gaussian mixture classification task]]", "[[Linear predictor]]", "[[Stochastic gradient flow]]", "[[Logistic loss]]", "[[No explicit regularization]]", "[[Gaussian initialization of the weights of a single-layer network]]"]
review: draft
---

In the two-cluster [[Gaussian mixture classification task]] with a [[Linear predictor|linear predictor]], trained by [[Stochastic gradient flow]] on the [[Logistic loss|logistic loss]] with [[No explicit regularization|no ridge penalty]], the generalization error at long times falls when a smaller fraction of the examples is active at each instant. The source reports that the noise of a smaller batch shifts the early-stopping minimum of the generalization error to larger times and that, in the time window it shows, a batch smaller than the full one has a beneficial effect on the generalization error at long times, while the training accuracy reaches one. The solution of [[The trajectory of stochastic gradient flow on a Gaussian mixture is a self-consistent single-site process|the self-consistent process]] is reported to match the simulations.

```quote
the Persistent-SGD algorithm in the two-cluster model without regularization $\lambda=0$. We
clearly see a good match between the numerical simulations and the
theoretical curves obtained from DMFT, notably also for small values
of batchsize $b$ and dimension $d=500$. The figure shows
that there exist regions in control parameter space where Persistent SGD is able
to reach 100% training accuracy, while the generalization error is
bounded away from zero. Remarkably, we observe that the additional
noise introduced by decreasing the batch size $b$ results in a shift
of the early-stopping minimum of the generalization error at larger
times and that, on the time window we show, a batch size smaller than one has
a beneficial effect on the generalization error at long times.
```

## Method

The source trains the linear predictor on the two-cluster task at dimension $d=500$, with $\alpha=2$ examples per dimension, a noise level of $0.5$, no ridge penalty, a persistence time with $1/\tau=0.6$, and batch fractions $\beta=1$, $0.3$ and $0.1$; the learning rate is $0.2$ and the initial weights have variance $0.01$ (Section 5, Figure 1, left panel). It compares the generalization error of the simulations with the curves of the self-consistent process, and reports the training accuracy in the inset (Section 5).

> [!notation]
> - $\alpha$ — the number of training examples per input dimension in the source's experiment.

## Remarks

- **What the finding is about.** It concerns the batch fraction of the algorithm and not the architecture: the same linear predictor is trained in every run, and only the fraction of active examples changes.
- **The window.** The beneficial effect is reported for the time window shown in the figure; the source does not claim that it holds for all times, and the training accuracy reaches one while the generalization error stays away from zero (Section 5).
- **The dimension.** The simulations are at $d=500$ and the theory is the limit of large dimension; the two are compared in the same figure (Section 5, Figure 1).
- **The paper's symbols.** The source writes the batch fraction as `b` and the persistence time as `\tau`; this note uses $\beta$ for the fraction, because $b$ is the bias of a layer elsewhere in the wiki.
