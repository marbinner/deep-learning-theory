---
type: definition
kind: procedure
aliases: [Posterior predictive distribution]
summary: The distribution over labels that averages the model's distribution at a new input over the posterior of the parameters given the training sample.
axis: algorithm
source: "[[watanabe2022recent]]"
locator: "Section 2, Eqs. (7), (8)"
uses: ["[[Bayesian free energy]]"]
review: draft
---

Let the training set be a sample $S$ of $n$ examples from the true distribution $\mathcal{D}$, let the model assign to the labels a conditional density that the parameter $\theta$ fixes, and let $\varrho(\theta)$ be a prior density on the parameters, so that the marginal likelihood $\mathbb{P}(S)$ is the [[Bayesian free energy|evidence of the sample]]. The **posterior density** of the parameters is the prior times the likelihood, divided by the marginal likelihood,

$$\mathbb{P}(\theta \mid S) = \frac{\varrho(\theta) \, \mathbb{P}(S \mid \theta)}{\mathbb{P}(S)} ,$$

and the **Bayes predictive distribution** of the label of a new input $x$ is the model's density averaged over that posterior,

$$\mathbb{P}(y \mid x, S) = \int \mathbb{P}(y \mid x, \theta) \, \mathbb{P}(\theta \mid S) \, \mathrm{d}\theta .$$

The predictor is therefore a distribution over labels and not a parameter vector: it is the average of the predictions of every parameter, weighted by how well the parameters explained the sample and by the prior.

```quote
The posterior distribution and the posterior
predictive distribution using a candidate pair
eqs. (1) and (2) are defined
respectively by

$\displaystyle p(\theta|X^{n})$
$\displaystyle=\frac{1}{p(X^{n})}\pi(\theta)\prod_{i=1}^{n}p(X_{i}|\theta),$

(7)

$\displaystyle p(x|X^{n})$
$\displaystyle=\int p(x|\theta)p(\theta|X^{n})d\theta,$
```

## Remarks

- The source writes the parameter as `\theta`, the prior as `\pi(\theta)` and the posterior predictive density as `p(x|X^{n})`; this note's prior is $\varrho(\theta)$, its posterior is $\mathbb{P}(\theta \mid S)$ and its predictive is $\mathbb{P}(y \mid x, S)$.
- The input of the predictive distribution is written $x$ in the source and $\mathbb{P}(x \mid X^{n})$ there is the density of the whole observation; in a regression model the observation is the pair of an input and a label, and this note writes the predictive of the label at a given input.
- It is not a parameter estimate: the maximum a posteriori estimate and the maximum likelihood estimate are point predictors, and the source of this note reports that in a singular model their leading error is generally larger than that of the predictive distribution ([[murfet2023deep]], Section 5). What the average error of the predictive distribution is, in terms of the learning coefficient, is [[The average generalization error of the Bayes predictive distribution is the learning coefficient over the sample size]].
