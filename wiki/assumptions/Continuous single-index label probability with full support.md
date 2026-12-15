---
type: assumption
summary: The binary label probability given the features is a continuous function of the projection on the signal, and its product with a standard normal has support unbounded in both directions.
axis: target
source: "[[montanari2019generalization]]"
locator: "Assumption 3"
review: draft
---

Let $\theta_{\star,n}$ and $\rho$ be as in [[Convergent covariance spectrum and signal alignment]], and let $q:\mathbb{R}\to[0,1]$ be continuous. For an independent standard normal variable $G\sim\mathcal{N}(0,1)$ and a label $Y\in\{-1,1\}$,

$$\mathbb{P}(Y=+1\mid G)=q(\rho G), \qquad \mathbb{P}(Y=-1\mid G)=1-q(\rho G).$$

The variable $T=YG$ is non-degenerate in both directions:

$$\inf\{r\in\mathbb{R}:\mathbb{P}(T<r)>0\}=-\infty, \qquad \sup\{r\in\mathbb{R}:\mathbb{P}(T>r)>0\}=+\infty.$$

```quote
Define $T=YG$ where

$$\mathbb{P}(Y=1\mid G)=1-\mathbb{P}(Y=-1\mid G)=f(\rho\cdot G),\quad G\sim\mathsf{N}(0,1).$$ (1.12)

We assume $f:\mathbb{R}\to[0,1]$ to be continuous, and it satisfies the following non-degeneracy condition:

$$\inf\Big\{x:\mathbb{P}(T<x)>0\Big\}=-\infty\penalty\ \penalty\ \text{and}\penalty\ \penalty\ \sup\Big\{x:\mathbb{P}(T>x)>0\Big\}=\infty\,.$$
```

> [!notation]
> - $q$ — the label probability function, mapping a real projection to the probability of label $+1$.
> - $G$ — an independent standard normal variable.
> - $Y$ — a binary label, in $\{-1,1\}$.
> - $T$ — the product $YG$.
> - $r$ — a real threshold in the two support conditions.

## Remarks

- The source writes the label probability as `f` and the labels as `+1` and `-1`; this note writes the function $q$ to reserve $f$ for the output of a model.
- The non-degeneracy condition is satisfied when $q(x)\in(0,1)$ for every real $x$, as the source notes; it rules out labels that are deterministic functions of the projection or that lock to one class on a half-line.
- The labels of the training example are i.i.d. draws $(y_i,x_i)$ whose conditional law is given by this probability evaluated at the projection on $\theta_{\star,n}$.
