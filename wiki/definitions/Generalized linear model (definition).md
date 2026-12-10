---
type: definition
kind: object
summary: A label whose distribution depends on the input only through one projection of a hidden signal, passed through a known output function and additive noise.
axis: target
source: "[[barbier2019optimal]]"
locator: "Section 1, Eq. (1); Supplementary Section 1.1, Eq. (21)"
models: ["[[Generalized linear model]]"]
review: draft
---

A **generalized linear model** is a model of the labels in which the label depends on the input only through one projection of a signal. The signal $\theta^\star \in \mathbb{R}^d$ is drawn from a prior distribution on $\mathbb{R}^d$; the input is $x \in \mathbb{R}^d$; and the label is

$$y = \varphi\left(\frac{x^\top \theta^\star}{\sqrt{d}}, a\right) + \varepsilon ,$$

where $\varphi$ is a known output function of the projection and, possibly, of a noise variable $a$, and $\varepsilon$ is additive Gaussian noise of variance $\sigma^2$, independent of the input, the signal and $a$. The output function may be non-linear and may be stochastic in $a$, and a deterministic output function ignores $a$; the factor $1/\sqrt{d}$ keeps the projection of order one when the entries of the signal have a second moment of order one. The model is *linear* in the signal and *generalized* in the output: with $\varphi(z) = z$ it is linear regression, with $\varphi(z) = \mathrm{sign}(z)$ it is the perceptron, with $\varphi(z) = |z|$ it is the sign-less channel, which [[barbier2019optimal]] calls the real-valued analog of phase retrieval, and with $\varphi(z) = z^2$ it is real phase retrieval in the sense of [[mondelli2019fundamental]]. The prior is a product over the entries for the replica formula of [[barbier2019optimal]] ([[Product prior on the signal]]), and the uniform distribution on the sphere of radius $\sqrt{d}$ for the phase retrieval results of [[mondelli2019fundamental]] ([[Signal uniform on the sphere]]); the definition requires neither.

```quote
Given a $n$-dimensional vector ${\textbf{X}}^{\star}$, hidden to the statistician, he/she observes instead a $m$-dimensional vector Y where each component reads $\displaystyle Y_{\mu}=\varphi\Big(\frac{1}{\sqrt{n}}[\bm{\Phi}{\textbf{X}}^{\star}]_{\mu},A_{\mu}\Big)\,,\qquad 1\leq\mu\leq m\,,$ where $\bm{\Phi}$ is a $m\times n$ “measurement” or “data” matrix [...] The GLM generalizes the ordinary linear regression by allowing the output function $\varphi(z,A)$ to be non-linear and/or stochastic
```

> [!notation]
> - $a$ — the noise variable of the output function, drawn from a known distribution independently of the input.
> - $\varepsilon$ — the additive Gaussian noise of the output, with variance $\sigma^2$.
> - $z$ — the argument of the output function: the projection $x^\top \theta^\star / \sqrt{d}$ of the input on the signal.
> - $\mathrm{sign}$ — the sign function: $+1$ for a positive argument and $-1$ for a negative one.

## Remarks

- The source writes the dimension of the signal as `n`, the number of observations as `m` and the signal as `X^*`; this note writes the input dimension $d$, the number of samples $n$ and the signal $\theta^\star$. Its projection is then $x^\top \theta^\star / \sqrt{d}$, where the source writes `[\Phi X^*]_\mu / \sqrt{n}`. The source's prior over the signal is a product over its entries, `dP_0(x)=\prod_i dP_0(x_i)` ([[Product prior on the signal]]); this note states the definition for a general prior, since the phase retrieval results use a signal uniform on the sphere.
- The source's `A_\mu` is the noise variable of the output function and its `\sqrt{\Delta}Z_\mu` is the additive Gaussian noise; this note writes them $a$ and $\varepsilon$, with $\sigma^2$ for the source's `\Delta`.
- The model is a [[Single-index models (definition)|single-index model]] whose link is allowed to be stochastic: the projection is the one direction, and $\varphi(\cdot, a)$ is the link for a fixed $a$. The [[Linear model with additive noise]] is the case $\varphi(z) = z$ with no noise variable.
- The distribution of the inputs is no part of the definition: each result states whether the design is Gaussian, as in [[Gaussian design for phase retrieval]], or has independent entries of zero mean and unit variance, as in [[Random design with independent entries]].
