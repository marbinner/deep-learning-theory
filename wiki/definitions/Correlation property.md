---
type: definition
kind: property
aliases: [Correlation property, Approximate correlation property]
summary: A pair of distributions and a family of models have the alpha-approximate correlation property when every model's loss on the shifted distribution is within alpha of a fixed monotone transform of its loss on the original one.
source: "[[miller2021accuracy]]"
locator: "Definition 1"
review: draft
---

A pair of distributions $D$, $D'$ and a family of models $\mathcal{M}$ have the **$\alpha$-approximate correlation property** under a loss function $\ell$ (for example, accuracy) and a monotone transform $\gamma : \mathbb{R} \to \mathbb{R}$ (for example, a linear function in the probit domain) if for every model $f \in \mathcal{M}$,

$$\left|\, \gamma\bigl(\mathbb{E}_{x,y \sim D}[\ell(f(x), y)]\bigr) - \mathbb{E}_{x,y \sim D'}[\ell(f(x), y)] \,\right| \;\leq\; \alpha .$$

The property says that one fixed curve $\gamma$, the same for every model of the family, takes the loss on the original distribution to the loss on the shifted one within error $\alpha$. With $\ell$ the accuracy and $\gamma$ a line in the probit domain, it is the precise form of the linear trend: the trend is a property of the pair of distributions and the family, not of each model.

> [!notation]
> - $D$ — the original distribution of the pair; the shifted one is $D'$.
> - $\mathcal{M}$ — the family of models the property is stated for.
> - $\gamma$ — the monotone transform that relates the two losses; in the probit domain it is a line.
> - $\alpha$ — the error of the approximation: the property holds with $\alpha = 0$ when the transform is exact.

```quote
A pair of distributions $D$, $D^{\prime}$ and a family of models $\mathcal{M}$ have the $\alpha$-approximate correlation property under loss function $\ell$ (e.g., accuracy) and monotone transform function $\gamma:\mathbb{R}\rightarrow\mathbb{R}$ (e.g., a linear function in probit domain) if for all models $f\in\mathcal{M}$ we have

$$\left|\,\gamma\left(\mathop{\mathbb{E}}_{x,y\sim D}\left[\ell(f(x),y)\right]\right)\;-\;\mathop{\mathbb{E}}_{x,y\sim D^{\prime}}\left[\ell(f(x),y)\right]\,\right|\;\leq\;\alpha\;.$$
```

## Remarks

- The property is asymmetric in the two distributions: $\gamma$ maps the loss on $D$ to the loss on $D'$, and the same pair read the other way needs its own transform.
- The source states the property with the expected loss of the model under each distribution, while its experiments plot the empirical accuracy on one test set of each; the confidence intervals of those plots are what the experiments measure the property with.
- [[Conjecture 1 of Miller et al - ERM models have the approximate correlation property on common shifts]] states when the source conjectures that the property holds: for empirical risk minimization and shifts such as CIFAR-10 → CIFAR-10.1.