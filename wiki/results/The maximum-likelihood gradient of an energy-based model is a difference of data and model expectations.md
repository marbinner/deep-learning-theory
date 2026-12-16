---
type: result
summary: "The gradient of the expected negative log-likelihood of an energy-based model is the data expectation of the energy's parameter gradient minus its expectation under the model."
rigor: proved
kind: theorem
provenance: published
source: "[[nijkamp2020anatomy]]"
locator: "Section 2.1, Eqs. (4)–(7)"
assumes: ["[[Energy-based model (definition)]]", "[[Maximum-likelihood objective of an energy-based model]]", "[[Differentiable energy with integrable parameter derivatives and finite partition function]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Energy-based models]]"]
architectures: ["[[Energy-based models]]"]
review: draft
---

Let $q_\theta$ be an [[Energy-based model (definition)|energy-based model]] with energy potential $U_\theta$ and normalizing constant $Z(\theta)$, trained under [[Maximum-likelihood objective of an energy-based model|maximum-likelihood training]], and suppose the energy and the data distribution satisfy [[Differentiable energy with integrable parameter derivatives and finite partition function]]. Then the gradient of the expected negative log-likelihood is

$$\nabla_\theta J(\theta) = \mathbb{E}_{x\sim\mathcal{D}}\bigl[\nabla_\theta U_\theta(x)\bigr] - \mathbb{E}_{x\sim q_\theta}\bigl[\nabla_\theta U_\theta(x)\bigr],$$

the difference between the expectation of the energy gradient over the data and its expectation over the current model.

```quote
We can minimize $\mathcal{L}(\theta)$ by finding the roots of the derivative

$\displaystyle\frac{d}{d\theta}\mathcal{L}(\theta)$
$\displaystyle=\frac{d}{d\theta}\log Z(\theta)+\frac{d}{d\theta}E_{q}[U(X;\theta)].$

(5)

The term $\frac{d}{d\theta}\log Z(\theta)$ is intractable, but it can be expressed

$\displaystyle\frac{d}{d\theta}\log Z(\theta)=-E_{p_{\theta}}\left[\frac{\partial}{\partial\theta}U(X;\theta)\right].$

(6)

The gradient used to learn $\theta$ then becomes

$\displaystyle\frac{d}{d\theta}\mathcal{L}(\theta)$
$\displaystyle=\frac{d}{d\theta}E_{q}[U(X;\theta)]-E_{p_{\theta}}\left[\frac{\partial}{\partial\theta}U(X;\theta)\right]$

(7)

$\displaystyle\approx\frac{\partial}{\partial\theta}\left(\frac{1}{n}\sum_{i=1}^{n}U(X^{+}_{i};\theta)-\frac{1}{m}\sum_{i=1}^{m}U(X_{i}^{-};\theta)\right)$

(8)

where $\{X^{+}_{i}\}_{i=1}^{n}$ are i.i.d. samples from the data distribution $q$ (called positive samples since probability is increased), and $\{X_{i}^{-}\}_{i=1}^{m}$ are i.i.d. samples from current learned distribution $p_{\theta}$ (called negative samples since probability is decreased). In practice, the positive samples $\{X^{+}_{i}\}_{i=1}^{n}$ are a batch of training images and the negative samples $\{X_{i}^{-}\}_{i=1}^{m}$ are obtained after $L$ iterations of MCMC sampling.
```

> [!notation]
> - $J(\theta)$ — the expected negative log-likelihood of the model at parameters $\theta$, up to a constant; see [[Maximum-likelihood objective of an energy-based model]].

## Proof

Under the regularity assumption of the statement the derivative passes inside the integral that defines $Z(\theta)$. Differentiating $\log Z(\theta)$ gives

$$\nabla_\theta \log Z(\theta) = -\frac{1}{Z(\theta)}\int_{\mathcal{X}} \nabla_\theta U_\theta(x)\exp\bigl(-U_\theta(x)\bigr)\,\mathrm{d}x = -\mathbb{E}_{x\sim q_\theta}\bigl[\nabla_\theta U_\theta(x)\bigr].$$

Adding $\mathbb{E}_{x\sim\mathcal{D}}[\nabla_\theta U_\theta(x)]$, the derivative of the data term in $J(\theta)=\log Z(\theta)+\mathbb{E}_{x\sim\mathcal{D}}[U_\theta(x)]$, gives the identity. The source obtains the same expression as its Eqs. (5)–(7).

## Remarks

- The source writes the objective as $\mathcal{L}(\theta)$, the model density as $p_\theta$, and the data distribution as $q$; this note writes $J$, $q_\theta$ and $\mathcal{D}$ to match the wiki's notation.
- The first expectation is over the data and is estimated by the average over a batch of training examples. The second is over the model and is generally intractable because it requires sampling from $q_\theta$; the source's Eq. (8) replaces it by the average over negative samples from a finite number of MCMC steps.
- The identity is exact for the objective and the model distributions. It says nothing about how MCMC samples approximate the model expectation, nor whether an optimizer reaches a stationary point.
