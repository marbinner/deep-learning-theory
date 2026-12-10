---
type: assumption
summary: The readout coefficients of a random features model have a centred Gaussian prior whose variance is the ridge penalty, and the labels have a Gaussian likelihood of the inverse training error.
axis: algorithm
source: "[[baek2023asymptotics]]"
locator: "Section 2.2"
assumes: ["[[Random features model (definition)]]"]
models: ["[[Random features model]]"]
review: draft
---

The coefficients $a \in \mathbb{R}^m$ of a [[random features model (definition)|random features model]] with $m$ features have the centred Gaussian prior

$$a \sim \mathcal{N}\Bigl(0, \varpi^{-1} \frac{\psi_1 \psi_2 \lambda}{d} I_m \Bigr),$$

and the labels have the Gaussian likelihood $\mathbb{P}(y_i \mid X, a) \sim \mathcal{N}\bigl(f(x_i; a), \varpi^{-1}\bigr)$, with $f$ the random features model, $\lambda$ the ridge penalty, the two ratios of the sizes of [[proportional asymptotics]] and $\varpi$ a precision that the source sets to the inverse of the training error of the ridge predictor. The posterior of $a$ given the training set is then Gaussian, centred at the ridge predictor $\hat a$ and with a covariance that the penalty scales, and the source notes that the likelihood need not agree with the process that generated the labels.

```quote
The objective function (4) can be interpreted as a MAP estimation problem for an equivalent Bayesian model. Formally, we adopt a $d$-dependent weight prior distribution, denoted $p(\boldsymbol{a})$, and also a normal likelihood, denoted $p(\boldsymbol{y}|\boldsymbol{X},\boldsymbol{\Theta},\boldsymbol{a})$, centered around a function in the class (3) with variance $\phi^{-1}$. [...] The normal likelihood model need not agree with the generating process (2), as is often the case for Bayesian deep learning.
```

> [!notation]
> - $\varpi$ — the precision of the likelihood of the labels: the inverse of its variance.


## Remarks

- The condition turns a ridge fit into a posterior: the penalty of the ridge objective is the log prior, and the maximizer of the posterior is the ridge predictor. What is new is the spread around it.
- The prior is improper as $\lambda \to 0^+$, a flat prior on the coefficients; the source says so and calls the limit a vague prior.
- The precision is chosen from the training error rather than being given, so the posterior is not the posterior of a stated model: the source calls this a coherent update and notes that the likelihood need not be the generating process.
- The source writes the precision as `\phi`; this wiki writes the activation $\varphi$, so the precision is $\varpi$ here. It writes the two ratios of the sizes as `psi_{1,d}` and `psi_{2,d}`; they are $\psi_1$ and $\psi_2$ here, as in [[proportional asymptotics]].