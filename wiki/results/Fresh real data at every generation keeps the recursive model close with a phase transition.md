---
type: result
summary: "In the fresh data loop, fresh real samples are drawn at every generation alongside synthetic samples; the expected distance of the generative model to the reference distribution converges to a limit set by the data amounts."
rigor: empirical
provenance: published
source: "[[alemohammad2024self]]"
locator: "Sections 5.2 and 5.3"
unreported: [initialization, objective]
architectures: ["[[Diffusion models]]"]
shows: []
uses: ["[[Recursive training on generated data]]"]
about: "[[Model collapse]]"
review: draft
---

In the fresh data loop, where every generation after the first is trained on a fixed number of fresh real samples drawn from the reference distribution plus a fixed number of synthetic samples from the previous model, the degradation of the fully synthetic loop does not occur: the expected Wasserstein distance and FID of the generative model to the reference distribution converge to a limiting value after a few iterations, and that limit depends only on the amounts of real and synthetic data and the sampling bias, not on the number of initial samples. The initial model is eventually forgotten. But the limit is not always good: comparing it with a model trained only on real data of an effective sample size, there is a phase transition in the amount of synthetic data — for small amounts the synthetic data effectively increase the number of real samples, and beyond a threshold they effectively reduce it; more sampling bias lowers the threshold.

> [!notation]
> - $\beta$ — the sampling bias of the synthetic samples: how much of the true distribution they cover. The source writes it $\lambda$, which the wiki reserves for a penalty.

```quote
Interestingly, for both model types, we found that the Wasserstein distance/FID converged to a limiting value after a few iterations, and that this limiting value was independent of $n_{ini}$.
In other words, for a given combination of model type and ground truth distribution $\mathcal{P}_{r}$, we observed that
the final outcome only depends on $(n_{r},n_{s},{\lambda})$, that is,

$\displaystyle\lim_{t\rightarrow\infty}\mathbb{E}[\mathrm{dist}(\mathcal{G}^{t},\mathcal{P}_{r})]=\mathrm{WD}(n_{r},n_{s},{\lambda}).$
```

## Method

The fresh data loop of [[alemohammad2024self]]: the first generation is trained on real samples; every later generation is trained on fresh real samples drawn independently from the reference distribution plus synthetic samples from the previous generation, sampled with bias $\beta$. Two model families: a multivariate Gaussian with unbiased moment estimation (dimension 100), and a conditional MNIST DDPM (500 steps). The Wasserstein distance (Gaussian, with LeNet features for MNIST) and FID are measured per generation for different amounts of data; the limit point is computed by Monte-Carlo simulation and compared with models trained only on real data to obtain the effective sample size.

## Remarks

- The finding is the positive counterpart of the fully synthetic loop: fresh real data at every generation prevent the unbounded drift, and the limit is set by the data amounts, not by the initial model.
- The phase transition is the source's own framing: synthetic data can help (they transfer previously used real data to subsequent generations and increase the effective dataset size) or hurt (beyond a threshold they reduce the effective sample size), and the threshold depends on the sampling bias.
- The measurements are distributional (Wasserstein distance, FID); no downstream task is trained on the generated data. The source says whether the limiting behaviour extends beyond the Gaussian setting is unclear.
