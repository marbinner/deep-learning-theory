---
type: definition
kind: quantity
summary: The expected logarithm of the normalizing constant of the posterior over the signal of a generalized linear model, divided by the input dimension.
source: "[[barbier2019optimal]]"
locator: "Section 2, Eq. (2); Supplementary Section 1.1, Eqs. (25) and (30)"
uses: ["[[Generalized linear model (definition)]]"]
assumes: ["[[Product prior on the signal]]"]
models: ["[[Generalized linear model]]"]
review: draft
---

Let the data follow a [[Generalized linear model (definition)]] with a [[Product prior on the signal|product prior]] $\mathcal{P}$, signal $\theta^\star$ and output channel $\mathcal{P}_{\mathrm{out}}$, and let the inputs be the rows of the design matrix $X$. The normalizing constant of the posterior over the signal is

$$Z(y, X) = \int \prod_{j=1}^{d} \mathcal{P}(\mathrm{d}\theta_j) \prod_{i=1}^{n} \mathcal{P}_{\mathrm{out}}\left(y_i \,\middle|\, \frac{x_i^\top \theta}{\sqrt{d}}\right),$$

where $\mathcal{P}$ is the distribution of an entry of the signal and $\mathcal{P}_{\mathrm{out}}$ is the output channel, the conditional distribution of a label given the projection. The **free entropy** of the model is

$$h = \frac{1}{d}\, \mathbb{E} \log Z(y, X),$$

the expectation being over the signal, the design matrix and the labels. It is minus the conditional entropy of the labels given the design, per dimension, and up to an additive constant it is the mutual information per dimension between the signal and the labels.

```quote
According to the Bayes formula this posterior is $\displaystyle dP({\textbf{x}}|{\textbf{Y}},\bm{\Phi})$ $\displaystyle=\frac{1}{\mathcal{Z}({\textbf{Y}},\bm{\Phi})}dP_{0}({\textbf{x}})\prod_{\mu=1}^{m}P_{\rm out}\Big(Y_{\mu}\Big|\frac{1}{\sqrt{n}}[\bm{\Phi}{\textbf{x}}]_{\mu}\Big)$ [...] The main quantity of interest here is the associated averaged free entropy (or minus the averaged free energy) $\displaystyle f_{n}\vcentcolon=\frac{1}{n}\mathbb{E}\log\mathcal{Z}({\textbf{Y}},\bm{\Phi})\,.$
```

> [!notation]
> - $\mathcal{P}$ — the distribution of an entry of the signal.
> - $\mathcal{P}_{\mathrm{out}}$ — the output channel: the conditional distribution of a label given the projection, with density $\mathcal{P}_{\mathrm{out}}(y \mid z)$.
> - $Z$ — the normalizing constant of the posterior over the signal, the partition function of the model.
> - $h$ — the free entropy of the model: the expected logarithm of the partition function per dimension.

## Remarks

- The source divides by the dimension of the signal, which it writes `n`, not by the number of samples, which it writes `m`; this note divides by the input dimension $d$ for the same quantity, so $h$ is per dimension and not per sample.
- The source calls $Z$ the partition function and writes the posterior in the measure form; this note writes the integral over the prior measure, which is the same object.
- The free entropy is the quantity whose limit the replica formula determines, in [[Replica-symmetric free entropy of a generalized linear model]]; the minimum mean-square error is the second moment $\rho$ of an entry of the signal minus the overlap at the maximum of the potential ([[barbier2019optimal]], Section 2.2).
