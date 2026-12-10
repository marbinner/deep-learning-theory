---
type: definition
kind: object
summary: "A prior that is conjugate to a sampling model when the posterior stays in the same parametric family as the prior, so that the update is closed form."
source: "[[arbel2023primer]]"
locator: "Section 3.2"
uses: ["[[Bayes rule]]"]
review: draft
---

Let a model assign to the data of a sample the likelihood $\mathbb{P}(S \mid \theta)$ with parameter $\theta$, and let the prior on $\theta$ be the density $\varrho(\theta)$. The prior is **conjugate** to the sampling model when the posterior $\mathbb{P}(\theta \mid S)$ given by [[Bayes rule]] is a density of the same parametric family as the prior, with updated parameters: the update is closed form, and no approximation of the posterior is needed. The examples the source gives are the pairs [Gaussian, Gaussian], [beta, binomial] and [gamma, Poisson], and every model of the exponential family has some conjugate prior.

```quote
Let us mention the case of conjugacy: a prior is said to be conjugate to a sampling model if the posterior remains in the same parametric family. Classic examples of such conjugate pairs of [prior, model] include the [Gaussian, Gaussian], [beta, binomial], [gamma, Poisson], among others. These three pairs have in common the fact that their model belongs to the exponential family. More generally, any model from the exponential family possesses some conjugate prior.
```

## Remarks

- The source notes that the existence of conjugate priors is not a distinguishing feature of the exponential family: the Pareto distribution is a conjugate prior for the uniform model on an interval with a positive scalar parameter (Section 3.2).
- Conjugacy is a property of the pair of the prior and the model. The source does not tie it to Gaussian processes: for Gaussian process regression it notes only that the marginal likelihood and its derivatives are available, so its hyperparameters can be learned by type 2 maximum likelihood (Section 3.4), and that a network whose prior over functions behaves like a Gaussian process has a posterior in function space that weakly converges to a Gaussian process only in the infinite-width limit (Section 5).
- A conjugate prior is chosen for computational convenience, the source says, and not necessarily because it encodes what the analyst believes; [[arbel2023primer]] treat priors that encode beliefs and priors that make the computation tractable as two different jobs (Section 3.2).
