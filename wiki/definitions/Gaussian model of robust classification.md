---
type: definition
kind: object
axis: [data, target]
summary: The two-cluster Gaussian mixture in which the class means are opposite vectors of norm the square root of the dimension and the inputs of each class are spherical Gaussians around their mean.
source: "[[schmidt2018adversarially]]"
locator: "2.1"
models: ["[[Gaussian mixture classification]]"]
review: draft
---

The **Gaussian model of robust classification** is a distribution on $\mathbb{R}^d \times \{\pm 1\}$: the label $y$ is uniform on $\{\pm 1\}$, and given the label the input is

$$x = y\,v^\star + \zeta, \qquad \zeta \sim \mathcal{N}(0, \nu I_d),$$

where $v^\star \in \mathbb{R}^d$ is the class mean, of norm approximately $\sqrt{d}$, and $\nu > 0$ is the variance of the input noise around the mean. The two classes are spherical Gaussian clouds around $v^\star$ and $-v^\star$, so $\nu$ controls their overlap and the task is easy when $\nu$ is small.

> [!notation]
> - $v^\star$ — the class mean of the Gaussian model: the centre of the cloud of the class labelled $+1$, of norm approximately $\sqrt{d}$.
> - $\nu$ — the variance of the input noise around the class mean.
> - $\zeta$ — the input noise of one example: a draw from the standard normal distribution in $\mathbb{R}^d$, scaled by $\sqrt{\nu}$.

```quote
Let $\theta^{\star}\in\mathbb{R}^{d}$ be the per-class mean vector and let $\sigma>0$ be the variance parameter. Then the $(\theta^{\star},\sigma)$-Gaussian model is defined by the following distribution over $(x,y)\in\mathbb{R}^{d}\times\{\pm 1\}$: First, draw a label $y\in\{\pm 1\}$ uniformly at random. Then sample the data point $x\in\mathbb{R}^{d}$ from $\mathcal{N}(y\cdot\theta^{\star},\sigma^{2}I)$.
```

## Remarks

- The source writes the class mean as `\theta^{\star}` and the noise scale as `\sigma`, with $\sigma^2$ the variance; this note writes $v^\star$ for the mean, because $\theta$ is the parameters of a model in this wiki, and $\nu$ for the variance, because $\sigma$ is the standard deviation of the label noise ([[Notation for data and models]]). The source's $\sigma^2$ is this note's $\nu$.
- The source uses the model with $\lVert v^\star \rVert = \sqrt{d}$ throughout, and in its theorems with a noise variance of order $\sqrt{d}$. Its lower bound draws the mean from the standard normal, whose norm is $\sqrt{d}$ up to fluctuations of order one, which is the "approximately" of the definition. The scale of the mean matters for the sample complexity: the signal-to-noise ratio of one sample is $\lVert v^\star \rVert^2/\nu$, which falls as $d$ grows when $\nu$ grows as $\sqrt{d}$.
- This is the two-cluster task of [[Gaussian mixture classification]] with the cluster centres at $\pm v^\star$ rather than at $\pm v^\star/\sqrt{d}$, and with the noise variance called $\nu$ there too. A page that uses both should check which scale of the centre it needs: the bounds on robust generalization are stated for centres of norm $\sqrt{d}$.
