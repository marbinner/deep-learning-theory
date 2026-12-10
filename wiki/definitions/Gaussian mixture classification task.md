---
type: definition
kind: object
summary: A classification task whose inputs are two Gaussian clouds around the opposite centres $\pm v^\star/\sqrt{d}$, or three clouds one of which is centred at the origin, with one label for each cluster.
axis: [data, target]
source: "[[mignacco2020dynamical]]"
locator: "Section 2, Eqs. (2) and (3)"
review: draft
---

The **Gaussian mixture classification task** has $n$ training examples whose inputs are a mixture of Gaussian clusters in $\mathbb{R}^d$. Each input is

$$x_i=c_i\,\frac{v^\star}{\sqrt{d}}+\sqrt{\nu}\,\zeta_i,\qquad \zeta_i\sim\mathcal{N}(0,I_d),$$

where $v^\star\in\mathbb{R}^d$ is a fixed vector of norm $\sqrt{d}$ that gives the direction of the clusters, $c_i$ is the coefficient of example $i$ in the mixture, and $\nu$ is the variance of the noise around the cluster centre.

- In the **two-cluster task** the coefficient is $c_i=\pm1$ with equal probability, so the inputs are two symmetric clouds around $v^\star/\sqrt{d}$ and $-v^\star/\sqrt{d}$, and the label is $y_i=c_i$.
- In the **three-cluster task** the coefficient is $c_i=0$ with probability one half and $c_i=\pm1$ otherwise, so the inputs are three clouds, one of them centred at the origin, and the label is $y_i=-1$ when $c_i=0$ and $y_i=1$ otherwise.

> [!notation]
> - $c_i$ — the coefficient of example $i$ in the mixture: which cluster its input belongs to.
> - $v^\star$ — the direction of the clusters: a fixed vector of norm $\sqrt{d}$.
> - $\nu$ — the variance of the input noise around a cluster centre.
> - $\zeta_i$ — the standard normal part of the input of example $i$.

```quote
The patterns ${\bf x}_{\mu}$ are given by

$${\bf x}_{\mu}=c_{\mu}\frac{{\bf v^{\ast}}}{\sqrt{d}}+\sqrt{\Delta}\,{\bf z}_{\mu},\quad\quad{\bf z}_{\mu}\sim\mathcal{N}({\bf 0},{\bf I}_{d}),\ \ \ \ \ \mu=1,...n\>.$$

(2)

Without loss of generality, we choose a basis where ${\bf v}^{\ast}=(1,1,...1)\in\mathbb{R}^{d}$.

#### Two-cluster dataset:

We will illustrate our results on a two-cluster example where the coefficients $c_{\mu}$ are
taken at random $c_{\mu}=\pm 1$ with equal probability.
Therefore one has two symmetric clouds of Gaussian points centered around two vectors ${\bf v}^{\ast}$ and $-{\bf v}^{\ast}$.
The labels of the data points are fixed by $y_{\mu}=c_{\mu}$.
```

## Remarks

- The source writes the input dimension as `d`, the example index as `\mu`, the variance of the noise as `\Delta`, and the normal part of the input as `{\bf z}_\mu`; this note uses $d$, $i$, $\nu$ and $\zeta_i$, because the letter `Delta` is the derivative of the loss in [[The kernels of a wide network obey self-consistent saddle-point equations]] and `z` is a pre-gradient there.
- The two-cluster task is linearly separable when the noise is small enough, and the three-cluster task is not: the source says a good generalization error cannot be obtained there by separating the points linearly (Section 2).
