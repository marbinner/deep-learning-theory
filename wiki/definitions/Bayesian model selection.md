---
type: definition
kind: procedure
aliases: [Bayesian model comparison, Model selection by marginal likelihood]
summary: Choosing among models by the posterior of the model given the data, which for a uniform prior over the models is the model with the highest marginal likelihood.
source: "[[arbel2023primer]]"
locator: "Section 3.4"
uses: ["[[Marginal likelihood]]", "[[Bayes rule]]"]
review: draft
---

Let $\mathcal{M}_1, \dots, \mathcal{M}_K$ be a set of models of the data, each with its own parameters and prior, and let a prior probability $\mathbb{P}(\mathcal{M}_k)$ express the preference for each before the data is seen. **Bayesian model selection** computes the posterior of the model itself,

$$\mathbb{P}(\mathcal{M}_k \mid S) \propto \mathbb{P}(\mathcal{M}_k) \, \mathbb{P}(S \mid \mathcal{M}_k), \qquad \mathbb{P}(S \mid \mathcal{M}_k) = \int \mathbb{P}(S \mid \theta, \mathcal{M}_k) \, \varrho(\theta \mid \mathcal{M}_k) \, \mathrm{d}\theta ,$$

where $\mathbb{P}(S \mid \mathcal{M}_k)$ is the [[Marginal likelihood]] of the sample under the model, the likelihood averaged over the model's prior. With a uniform prior over the models, selecting the model with the highest posterior is selecting the one with the highest marginal likelihood; the ratio of the marginal likelihoods of two models is the **Bayes factor**.

```quote
Given a dataset $\mathcal{D}$, we then wish to evaluate the posterior distribution

$$p(\mathcal{M}_{i}|\mathcal{D})\propto p(\mathcal{M}_{i})p(\mathcal{D}|\mathcal{M}_{i}).$$

The model evidence $p(\mathcal{D}|\mathcal{M}_{i})$ describes the probability that the data were generated from each individual model $\mathcal{M}_{i}$ (Bishop and Nasrabadi,, 2006).
```

> [!notation]
> - $\mathcal{M}_k$ — the $k$-th model of the set of models being compared; the source writes $\mathcal{M}_{i}$.

## Remarks

- The source calls the marginal likelihood the model evidence and notes that it can be viewed as a likelihood over the space of models, with the parameters marginalized out; with derivatives available, as for Gaussian process regression, its maximization over hyperparameters is type 2 maximum likelihood, which the source reports often gives better hyperparameters than cross-validation (Section 3.4).
- Selecting by the marginal likelihood is not the same as inference over the parameters of one model: the source contrasts type 2 maximum likelihood with Bayesian inference, which finds the posterior over the parameters for a given model (Section 3.4).
- For a model with many parameters the marginal likelihood is intractable and an approximation stands in for it, such as the one of the [[Laplace approximation]] ([[Bayesian deep learning]]).
