---
type: definition
kind: object
axis: [data, target]
summary: A binary task on the hypercube in which the two classes are opposite vertices and each coordinate of an input agrees with its class vertex with probability one half plus a bias.
source: "[[schmidt2018adversarially]]"
locator: "Section 2.2"
review: draft
---

The **Bernoulli model of robust classification** is a distribution on $\{\pm 1\}^d \times \{\pm 1\}$. The label $y$ is uniform on $\{\pm 1\}$. Given the label, each coordinate of the input is independent and equals $y\,u^\star_j$ with probability $1/2 + \tau$ and $-y\,u^\star_j$ with probability $1/2 - \tau$, where $u^\star \in \{\pm 1\}^d$ is the class vertex and $\tau > 0$ is the class bias. The two classes are the vertices $u^\star$ and $-u^\star$ of the hypercube, each coordinate of an input agreeing with its class vertex with probability one half plus $\tau$, so a larger $\tau$ makes the task easier.

> [!notation]
> - $u^\star$ — the class vertex of the Bernoulli model: the vertex of the hypercube that the inputs of the class labelled $+1$ agree with on each coordinate with probability one half plus the class bias.
> - $\tau$ — the class bias of the Bernoulli model: the excess over one half of the probability that a coordinate of an input agrees with its class vertex.

```quote
Let $\theta^{\star}\in\{\pm 1\}^{d}$ be the per-class mean vector and let $\tau>0$ be the class bias parameter.
Then the $(\theta^{\star},\tau)$-Bernoulli model is defined by the following distribution over $(x,y)\in\{\pm 1\}^{d}\times\{\pm 1\}$:
First, draw a label $y\in\{\pm 1\}$ uniformly at random from its domain.
Then sample the data point $x\in\{\pm 1\}^{d}$ by sampling each coordinate $x_{i}$ from the distribution

$$x_{i}\;=\;\begin{cases}\phantom{-}y\cdot\theta^{\star}_{i}&\text{with probability}\;\nicefrac{{1}}{{2}}+\tau\\
-y\cdot\theta^{\star}_{i}&\text{with probability}\;\nicefrac{{1}}{{2}}-\tau\end{cases}\;.$$
```

## Remarks

- The source writes the class vertex as `\theta^{\star}`; this note writes $u^\star$, because $\theta$ is the parameters of a model in this wiki and the class mean of [[Gaussian model of robust classification]] is written with another letter.
- The model is built to resemble MNIST, where most pixels are almost black or white and the images therefore lie near vertices of a hypercube (Section 2.2 of the source). It has the same sample complexity as the Gaussian model for standard classification when the class bias is about the inverse of the noise scale of that model, and a different one for robust classification.
- The coordinates are binary, so an $\ell_\infty$ perturbation of radius below one moves every coordinate but cannot change its sign: this is what the thresholding classifier of [[Thresholded class-weighted mean classifier]] exploits.
