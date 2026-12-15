---
type: assumption
aliases: [Mean shift with rescaled isotropic noise]
summary: The shifted distribution keeps the balanced Gaussian form, rescaling the noise by a positive factor and moving the signal by a random direction of a fixed length, independent of the classifier.
axis: data
source: "[[miller2021accuracy]]"
locator: "Section 7.1, Eq. (1)"
review: draft
---

The shifted distribution $D'$ is of the same form as the original one of [[Balanced Gaussian binary classification with isotropic class noise]], with the signal $\mu$ and the noise level $\sigma$ replaced by

$$\mu' = \alpha \mu + \beta \Delta \qquad \text{and} \qquad \sigma' = \gamma \sigma,$$

where $\alpha$, $\beta$, $\gamma > 0$ are fixed scalars and $\Delta$ is drawn uniformly from the unit sphere $\mathbb{S}^{d-1}$. The shifted distribution is then a random object, determined by the draw of $\Delta$. The classifiers that the statement compares are fitted from the training data alone, so each is independent of $\Delta$: the shift is not chosen with any knowledge of the models it is evaluated on.

```quote
We model the distribution shift as a change in $\sigma$ and $\boldsymbol{\mu}$.
Specifically, we assume that the shifted distribution $D^{\prime}$ corresponds to shifted parameters

$$\boldsymbol{\mu}^{\prime}=\alpha\cdot\boldsymbol{\mu}+\beta\cdot\boldsymbol{\Delta}~~\quad\mbox{and}\quad~~\sigma^{\prime}=\gamma\cdot\sigma$$

(1)

where $\alpha,\beta,\gamma>0$ are fixed scalars and $\boldsymbol{\Delta}$ is uniformly distributed on the sphere in $\mathbb{R}^{d}$. Note that in our setting $D^{\prime}$ is a random object determined by the draw of $\boldsymbol{\Delta}$.
```

> [!notation]
> - $D$ — the data distribution of the training set; the source writes the original distribution $D$ and the shifted one $D'$, and the shifted one is the object this note defines from it.
> - $\alpha$ — the factor by which the shift scales the signal along its original direction.
> - $\beta$ — the length, in units of the signal, of the random part of the shift.
> - $\gamma$ — the factor by which the shift scales the noise.
> - $\Delta$, $\boldsymbol{\Delta}$ — the direction of the random part of the shift, uniform on the unit sphere; the source writes it in bold.

## Remarks

- The factor $\alpha/\gamma$ is the whole of the deterministic part of the shift: it alone sets the slope of the linear trend that [[Under a mean shift with rescaled noise the probit accuracy of a linear classifier lies on a line]] bounds.
- The independence of $\Delta$ from the classifier is what makes the bound hold for every model at once. Section 7.2 of the source shows that an adversary who chooses $\Delta$ with knowledge of the tested models makes the relation between the two accuracies highly non-linear, and that pretraining on data that carries information about $\Delta$ can lift a model above the line.
- A shift with $\beta = 0$ is a pure rescaling of the signal and the noise, and the trend then holds with no randomness at all: the source notes that for inputs of class $y$ drawn from a Gaussian with mean $\mu y$ and covariance $\gamma \Sigma$ with a scalar $\gamma$, a linear trend holds for any signal covariance $\Sigma$, while a non-scalar change of covariance breaks it (Section 7.2).