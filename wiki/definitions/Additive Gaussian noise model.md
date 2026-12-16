---
type: definition
kind: object
summary: "A planted signal plus independent standard Gaussian noise against the noise alone, the hypothesis-testing model in which the low-degree likelihood ratio is computed."
axis: data
source: "[[kunisky2020notes]]"
locator: "Definition 2.1"
review: draft
---

Let $N$ be the number of coordinates of the observation, let $Z\in\mathbb{R}^N$ have independent standard normal entries, and let $\Xi$ be a random signal in $\mathbb{R}^N$ drawn from a prior distribution $\mathcal{P}$. The **additive Gaussian noise model** is the pair of distributions on $\mathbb{R}^N$ in which, under the planted distribution, the observation is $Y=\Xi+Z$, and under the null distribution, the observation is $Y=Z$.

```quote
Let $N=N(n)\in\mathbb{N}$ and let $\bm{X}$ (the “signal”) be drawn from some distribution $\mathcal{P}_{n}$ (the “prior”) over $\mathbb{R}^{N}$. Let $\bm{Z}\in\mathbb{R}^{N}$ (the “noise”) have i.i.d. entries distributed as $\mathcal{N}(0,1)$. Then, we define $\underline{\smash{\mathbb{P}}}$ and $\underline{\smash{\mathbb{Q}}}$ as follows.

- •

Under $\mathbb{P}_{n}$, observe $\bm{Y}=\bm{X}+\bm{Z}$.

- •

Under $\mathbb{Q}_{n}$, observe $\bm{Y}=\bm{Z}$.
```

> [!notation]
> - $N$ — the number of coordinates of the observation vector.
> - $\Xi$ — the signal vector, drawn from the prior distribution.
> - $\mathcal{P}$ — the prior distribution of the signal.
> - $Z$ — the noise vector, with independent standard normal entries.
> - $Y$ — the observation vector.

## Remarks

- The source writes the signal as `X`, the observation as `Y`, the noise as `Z`, the prior as `\mathcal{P}_n` and the dimension as `N`; this note writes $\Xi$ for the signal because $X$ is the matrix of training inputs in this wiki.
- The observation is a vector in $\mathbb{R}^N$; a matrix or tensor model is a special case with $\mathbb{R}^N$ identified with the set of arrays of that shape (Section 2.1 and Section 3.1 of [[kunisky2020notes]]).
- The model is the setting of the hypothesis test, not a model of supervised learning: there is no target function, no estimator and no training algorithm. A result about it is therefore independent of those parts of the setup.
