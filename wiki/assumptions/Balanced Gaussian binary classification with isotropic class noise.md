---
type: assumption
aliases: [Balanced Gaussian binary classification]
summary: Labels are uniform on the two classes and the input is an isotropic Gaussian whose mean is the label times a fixed signal vector.
axis: data
source: "[[miller2021accuracy]]"
locator: "Section 7.1"
review: draft
---

The label $y$ is uniform on $\{-1, 1\}$, and conditional on the label the input is an isotropic Gaussian in $\mathbb{R}^d$ whose mean is the label times a fixed signal vector $\mu$: $x \mid y \sim \mathcal{N}(\mu \cdot y, \sigma^2 I_d)$. The signal $\mu$ and the noise level $\sigma > 0$ are the same under every distribution the statement considers, unless it says otherwise.

```quote
We consider a simple binary classification problem where the label $y$ is distributed uniformly on $\{-1,1\}$ both in the original distribution $D$ and shifted distribution $D^{\prime}$. Conditional on $y$, we consider $D$ such that $\boldsymbol{x}\in\mathbb{R}^{d}$ is an isotropic Gaussian, i.e.,

$$\boldsymbol{x}\,|\,y\;\sim\;\mathcal{N}(\boldsymbol{\mu}\cdot y;\,\sigma^{2}I_{d\times d}),$$

for mean vector $\boldsymbol{\mu}\in\mathbb{R}^{d}$ and variance $\sigma^{2}>0$.
```

> [!notation]
> - $\mu$ — the signal of the task: the mean of the input of class $y = 1$.
> - $\Phi$ — the cumulative distribution function of the standard normal distribution.

## Remarks

- The two classes are mirror images of each other through the origin, and the Bayes accuracy of the task is $\Phi(\lVert\mu\rVert/\sigma)$, where $\Phi$ is the standard normal CDF.
- [[Isotropic Gaussian covariates]] is the same shape of assumption without the label: the mean $\mu \cdot y$ is the one part this setting adds.
- The same Gaussian class-conditional distributions are the standard task of the committee machine and of teacher–student setups; what this note fixes is only the input distribution and the balanced labels, not how the classifier is fitted.