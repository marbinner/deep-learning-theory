---
type: result
summary: In the Gaussian mean-shift model, the probit-transformed accuracy of a linear classifier on the shifted distribution lies within beta/(gamma sigma) sqrt(2 log(2/delta)/d) of alpha/gamma times the original one's, with probability 1 - delta.
rigor: proved
kind: theorem
provenance: published
source: "[[miller2021accuracy]]"
locator: "Theorem 1"
assumes: ["[[Balanced Gaussian binary classification with isotropic class noise]]", "[[Mean shift with rescaled isotropic noise]]", "[[Linear predictor]]"]
independent-of: [initialization, objective, algorithm, regime]
shows: ["[[Accuracy on the line]]"]
about: ["[[Distribution shift]]"]
models: ["[[Gaussian mixture classification]]"]
architectures: []
review: draft
---

Under [[Balanced Gaussian binary classification with isotropic class noise]] and a shift of [[Mean shift with rescaled isotropic noise]], let $\theta$ be the weight vector of any [[Linear predictor|linear classifier]] fitted from training data alone, so that $\theta$ is independent of the shift direction $\Delta$, and let $\delta \in (0, 1)$. With probability at least $1 - \delta$ over the draw of $\Delta$,

$$\left|\Phi^{-1}(\mathrm{acc}_{D'}(\theta)) - \frac{\alpha}{\gamma}\, \Phi^{-1}(\mathrm{acc}_{D}(\theta))\right| \;\leq\; \frac{\beta}{\gamma \sigma} \sqrt{\frac{2 \log \tfrac{2}{\delta}}{d}},$$

where $\mathrm{acc}_{D}$ and $\mathrm{acc}_{D'}$ are the accuracies of the classifier under the original and the shifted distribution, and $\Phi$ is the standard normal CDF. The deviation from the line of slope $\alpha/\gamma$ through the origin in the probit domain is of order $d^{-1/2}$ and vanishes in high dimension.

> [!notation]
> - $\mathrm{acc}$ — the accuracy of a classifier under a distribution, with the subscript naming it: $\mathrm{acc}_{D}$ under the original one $D$, $\mathrm{acc}_{D'}$ under the shifted one $D'$. The source writes the subscripts in upright type.
> - $\boldsymbol{\theta}$ — the weight vector of the classifier.
> - $\Phi$ — the cumulative distribution function of the standard normal distribution, and $\Phi^{-1}$ its inverse, the probit transform.
> - $\delta$ — the confidence parameter: the bound holds with probability at least $1 - \delta$ over the shift.

```quote
In the setting described above where $\boldsymbol{\Delta}$ is independent of $\boldsymbol{\theta}$, let $\delta\in(0,1)$. With probability at least $1-\delta$, we have

$$\left\lvert\Phi^{-1}\left(\mathrm{acc}_{D^{\prime}}(\boldsymbol{\theta})\right)-\frac{\alpha}{\gamma}\,\Phi^{-1}\left(\mathrm{acc}_{D}(\boldsymbol{\theta})\right)\right\rvert\;\leq\;\frac{\beta}{\gamma\sigma}\sqrt{\frac{2\log\nicefrac{{2}}{{\delta}}}{d}}\;.$$
```

```figure
id: mean-shift-probit-line
title: The probit accuracy on the shifted distribution against the one on the original, and the band of Theorem 1
about: The prediction of Theorem 1 for a linear classifier: the probit-transformed accuracy on the shifted distribution, phi-inverse of the accuracy, against the same transform of the accuracy on the original one. The grey line is the predicted line of slope alpha/gamma through the origin; the two coloured curves are the band of the theorem, the line plus and minus beta/(gamma sigma) sqrt(2 log(2/delta)/d), at the confidence delta of the control. The source states the theorem and simulates its setting with d = 10^5, alpha = 0.7, beta = 0.5 and gamma = 1 (Appendix E.3); the figure draws the bound over probit accuracies from -3 to 3.
x: probit accuracy on the original distribution | -3 .. 3
y: probit accuracy on the shifted distribution | -4 .. 4
control: delta | confidence delta | 0.001, 0.01, 0.1 | 0.01
control: alpha | signal factor alpha | 0.3 .. 1.5 step 0.1 | 0.7
control: beta | shift length beta | 0 .. 1.5 step 0.1 | 0.5
control: gam | noise factor gamma | 0.5 .. 2 step 0.1 | 1
control: sigma | noise level sigma | 0.5 .. 2 step 0.1 | 1
control: d | input dimension d | 100, 1000, 10000, 100000 | 100000
let: slope = alpha / gam
let: band = beta / (gam * sigma) * sqrt(2 * ln(2 / delta) / d)
series: the band above | slope * x + band | grey
series: the line | slope * x
series: the band below | slope * x - band | grey
```

## Proof

The source states the theorem is a direct consequence of concentration of measure and gives the proof in its Appendix E.1: for a Gaussian input the accuracy of a linear classifier is $\Phi(\theta^\top \mu / (\lVert\theta\rVert \sigma))$, the shift moves the argument by a term that concentrates, and the deviation of the probit-transformed accuracies from the line is bounded by $\frac{\beta}{\gamma\sigma}\sqrt{2\log(2/\delta)/d}$ because $\Delta$ is uniform on the sphere.

## Remarks

- The bound holds at once for every classifier that depends only on the training data: the probability is over the shift alone, and no property of the fitting rule enters. This is the model's version of the empirical fact that one line fits models trained with different losses and regularizations.
- The source simulates the setting with $d = 10^5$, $\alpha = 0.7$, $\beta = 0.5$ and $\gamma = 1$ (Appendix E.3): logistic and ridge regression agree with the predicted line, and nearest neighbours and random forests follow the same probit trend although the theorem does not cover them (its main text and Appendix E.3 write "random forests"; the caption of its Figure 6 writes "random features").
- Section 7.2 of the source shows three ways the line breaks when one condition is dropped: a shift direction chosen by an adversary who knows the models, pretraining data that carries information about $\Delta$, and a non-scalar signal covariance with an additive isotropic-noise shift.