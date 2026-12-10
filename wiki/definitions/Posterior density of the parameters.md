---
type: definition
kind: object
summary: "The conditional distribution of the parameters of a model given the training sample: the prior times the likelihood, normalized by the marginal likelihood."
source: "[[watanabe2022recent]]"
locator: "Section 2, Eq. (7)"
uses: ["[[Bayes rule]]", "[[Bayes predictive distribution]]"]
review: draft
---

Let the parameters $\theta$ of a model have the prior density $\varrho(\theta)$ and let the training sample $S$ of $n$ examples have the likelihood $\mathbb{P}(S \mid \theta)$ under the model at $\theta$. The **posterior density of the parameters** given the sample is the prior times the likelihood divided by the marginal likelihood $\mathbb{P}(S)$,

$$\mathbb{P}(\theta \mid S) = \frac{\varrho(\theta) \, \mathbb{P}(S \mid \theta)}{\mathbb{P}(S)},$$

the same object that [[Bayes rule]] defines and that [[Bayes predictive distribution]] averages the likelihood over to predict a new label. It is a distribution over the parameters, not a point: every value of $\theta$ is weighted by how well it explains the sample and by how much the prior favours it.

```quote
The posterior distribution and the posterior
predictive distribution using a candidate pair
eqs. (1) and (2) are defined
respectively by

$\displaystyle p(\theta|X^{n})$
$\displaystyle=\frac{1}{p(X^{n})}\pi(\theta)\prod_{i=1}^{n}p(X_{i}|\theta),$
```

> [!notation]
> - $\varrho(\theta)$ — the prior density on the parameters.

## Remarks

- The source writes the sample as $X^{n}=\{X_{1},\dots,X_{n}\}$, the prior as `\pi(\theta)` and the posterior as `p(\theta|X^{n})`; this wiki writes the sample $S$ and the prior $\varrho(\theta)$, as in [[Bayesian free energy]].
- The posterior is the conditional density of the parameters given the sample, read off the joint density $\varrho(\theta)\,\mathbb{P}(S \mid \theta)$ ([[Bayes rule]]); the two notes state the same object from the two sides.
- For a model with many parameters the normalizing constant is intractable, and the posterior is approximated rather than computed ([[Laplace approximation]], [[Bayesian deep learning]]).
