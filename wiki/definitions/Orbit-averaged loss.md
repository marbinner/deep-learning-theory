---
type: definition
kind: object
summary: The expected loss on a randomly transformed input, averaged over the augmentation distribution.
axis: objective
source: "[[chen2020group]]"
locator: "Equations (4) and (5)"
review: draft
---

Let $\Phi(\theta,x)$ be the loss at parameters $\theta$ on an input $x$, and let $g$ be drawn from the augmentation distribution. The **orbit-averaged loss** is

$$\bar\Phi(\theta,x):=\int_G \Phi(\theta,gx)\,\mathrm{d}\mathbb{Q}(g).$$

Minimizing the corresponding empirical average is therefore empirical risk minimization for the loss obtained by averaging the original loss over the augmentation distribution.

```quote
A key observation is that the update rule (3) corresponds to SGD on an augmented empirical risk, where we take an average over all augmentations according to the measure $\mathbb{Q}$: [...] and hence we can view the resulting estimator as an empirical risk minimizer of $\bar{R}_{n}=n^{-1}\sum_{i=1}^{n}\bar{L}(\theta,X_{i})$.
```

> [!notation]
> - $\Phi(\theta,x)$ — the loss at parameters $\theta$ on input $x$; the source writes `L` for it.
> - $\bar\Phi(\theta,x)$ — the orbit-averaged loss for input $x$.
> - $\bar R_n$ — the empirical average of the orbit-averaged loss over $n$ training inputs.
> - $g$ — a transformation drawn from the augmentation distribution.
> - $G$ — the group of transformations applied by augmentation.
> - $\mathbb{Q}$ — the distribution from which each transformation is drawn.

## Remarks

- For a finite group, [[chen2020group]] usually takes $\mathbb{Q}$ uniform; for a compact topological group it uses the Haar probability measure.
- Under [[Exact invariance in distribution]], the orbit average has the same population mean as the unaugmented loss and smaller covariance by the law of total covariance.
- The word “orbit” refers to the set of transformed inputs $Gx=\{gx:g\in G\}$; the average is over the distribution of transformations rather than necessarily over every orbit element.