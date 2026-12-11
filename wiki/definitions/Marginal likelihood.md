---
type: definition
kind: object
summary: "The likelihood of the training sample averaged over the prior: the normalizing constant of the posterior and the quantity whose logarithm is the Bayesian free energy."
source: "[[watanabe2022recent]]"
locator: "Section 2, the paragraph after Eq. (8)"
uses: ["[[Bayes rule]]", "[[Bayesian free energy]]"]
review: draft
---

Let the parameters $\theta$ of a model have the prior density $\varrho(\theta)$ and let the training sample $S$ of $n$ examples have the likelihood $\mathbb{P}(S \mid \theta)$ under the model at $\theta$. The **marginal likelihood** of the sample is the likelihood averaged over the prior,

$$\mathbb{P}(S) = \int \varrho(\theta) \, \mathbb{P}(S \mid \theta) \, \mathrm{d}\theta ,$$

the probability of the sample under the model with its parameters drawn from the prior. It is the normalizing constant of the [[Bayes rule]] and of the [[Posterior density of the parameters]], a number that does not depend on $\theta$, and minus its logarithm is the [[Bayesian free energy]]. Minimizing the free energy, which is equivalent to maximizing the marginal likelihood, is what the source says is employed in Bayesian model selection and hyperparameter optimization ([[watanabe2022recent]], Section 2).

```quote
$\displaystyle p(x|X^{n})$
$\displaystyle=\int p(x|\theta)p(\theta|X^{n})d\theta,$

(8)

where

$$p(X^{n})=\int\pi(\theta)\prod_{i=1}^{n}p(X_{i}|\theta)d\theta$$

is the marginal likelihood. The average and variance by using the posterior distribution $p(\theta|X^{n})$ are denoted by $\mathbb{E}_{\theta}[\;\;]$ and $\mathbb{V}_{\theta}[\;\;]$ respectively.
```

## Remarks

- The source writes the sample as $X^{n}=\{X_{1},\dots,X_{n}\}$ and the prior as `\pi(\theta)`; this wiki writes the sample $S$ and the prior $\varrho(\theta)$, as in [[Bayesian free energy]], which states the same integral and takes minus its logarithm as the free energy.
- The marginal likelihood is intractable for a model with many parameters: the integral has one dimension per parameter. It is what makes model comparison and hyperparameter tuning by evidence possible in principle and expensive in practice ([[Bayesian deep learning]], [[arbel2023primer]]).
- [[arbel2023primer]] call it the model evidence and note that it remains critical in model comparison and model selection through Bayes factors, even though it is irrelevant to the posterior, since it does not depend on the parameter.
