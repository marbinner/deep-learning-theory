---
type: definition
kind: quantity
aliases: [Bayesian model average, Posterior mean prediction]
summary: The mean of the posterior predictive distribution at an input, and its variance, which is the width the posterior leaves there.
source: "[[baek2023asymptotics]]"
locator: "Section 2.2, Equations (9) to (13)"
models: ["[[Random features model]]"]
review: draft
---

Let the parameters $\theta$ of a model have a prior and let $\mathbb{P}(\theta \mid \mathcal{D})$ be their posterior after the training set $\mathcal{D}$ of $n$ examples. The **posterior predictive distribution** of the label of a new input $x$ is the average of the likelihood over the posterior,

$$\mathbb{P}(y \mid x, \mathcal{D}) = \int \mathbb{P}(y \mid x, \theta) \, \mathbb{P}(\theta \mid \mathcal{D}) \, \mathrm{d}\theta ,$$

its mean $\hat f(x)$ is the posterior mean prediction, and its variance $s^2(x)$ is the **posterior predictive variance** at $x$. The expected posterior predictive variance averages $s^2$ over the distribution of the inputs, $\mathbb{E}_x\left[ s^2(x) \right]$, and equals the expected squared distance of a function drawn from the posterior from $\hat f$, plus the variance of the likelihood. That variance is not the variance of the noise of the generating model: the source sets it to the inverse of the training error of the ridge predictor, which is a different quantity and is decreasing in the number of samples.

> [!notation]
> - $s^2(x)$ — the posterior predictive variance at the input $x$.
> - $\varpi$ — the precision of the likelihood of the readout: its variance is $\varpi^{-1}$, and the source sets $\hat\varpi^{-1}$ to the training error of the ridge predictor.

```quote
The posterior predictive distribution, or Bayesian model average over the posterior of $\boldsymbol{a}$, is defined as

$$p(y\mid\boldsymbol{x},\boldsymbol{y},\boldsymbol{X},\boldsymbol{\Theta}):=\int_{\mathbb{R}^{N}}p(y\mid\boldsymbol{x},\boldsymbol{\Theta},\boldsymbol{a})~p(\boldsymbol{a}\mid\boldsymbol{y},\boldsymbol{X},\boldsymbol{\Theta})~d\boldsymbol{a},$$

(9)

where the posterior of $\boldsymbol{a}$ is a probability distribution placing higher mass near settings of $\boldsymbol{a}$ minimizing ridge objective (4)

[...]

The extra quantity introduced in the Bayesian formulation, $\phi$, governs how much the resulting posterior should concentrate around the ridge predictor (6). [...] Practitioners may adopt some prior distribution on this parameter and perform hierarchical inference. We adopt a simpler, empirical Bayes approach and choose it to maximize the marginal likelihood:

$$\widehat{\phi}^{-1}\equiv\widehat{\phi}^{-1}(\lambda):=\frac{\langle\boldsymbol{y},\boldsymbol{y}-\widehat{f}(\boldsymbol{X})\rangle}{n}.$$

(14)

This choice coincides with the training set error attained by predictor (4), so it will be decreasing as $N\to\infty$.

[...]

$$S_{RF}^{2}=\int||f-\widehat{f}||_{L^{2}}^{2}~dp(f\mid\boldsymbol{y},\boldsymbol{X},\boldsymbol{\Theta})+\phi^{-1},$$

(13)

where $p(f\mid\boldsymbol{y},\boldsymbol{X},\boldsymbol{\Theta})$ is the law of Gaussian process $f$ induced by the weight posterior $p(\boldsymbol{a}\mid\boldsymbol{y},\boldsymbol{X},\boldsymbol{\Theta})$.
```

## Remarks

- [[baek2023asymptotics]] write the expected posterior predictive variance in the second form, Equation (13), as the radius of the posterior credible ball around $\hat f$, and compare it with the risk of $\hat f$. In that form the source writes the first term as an integral over the functions the posterior draws and this note writes it as an expectation over the same posterior.
- The variance is a property of the posterior and not of the error: it can be large where the predictor is right. [[credible ball can be much wider than the risk]] is the source's statement of when the two come apart.
- With a Gaussian likelihood and a Gaussian posterior the whole predictive is Gaussian, so the variance alone describes it.