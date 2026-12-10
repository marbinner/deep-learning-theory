---
type: foundation
summary: "Prior, likelihood, posterior and the predictive distribution."
home: "[[Foundations]]"
prerequisites: ["[[Supervised learning setup]]"]
review: draft
---

> [!claim]
> A Bayesian treats the parameters of a model as unknowns with a distribution on them: the prior is that distribution before the data, the likelihood says how the data were generated at each parameter value, and Bayes' rule combines the two into the posterior, the distribution of the parameters given the sample. The prediction of a Bayesian is not one parameter value but the average of the likelihood over the posterior, the predictive distribution, whose width is the model uncertainty the posterior leaves; the marginal likelihood is the same average over the prior, and it is the quantity that compares one model with another.

**Bayesian inference** is the reading of a learning problem in which the parameters are random variables and the data update their distribution. It is one of the two settings in which the results of this wiki about generalization are stated: the other is the frequentist one, where the parameters are fixed unknowns and only the sample is random. The Bayesian setting is what makes the [[Bayes predictive distribution]], the [[Bayesian free energy]] and the learning curves of [[Singular learning theory]] into statements with a meaning, because each of them is about the posterior that Bayes' rule gives. This page fixes the objects the rest of the wiki uses and points at the pages that use them. The definitions follow the review of [[arbel2023primer]], which states the paradigm in Section 3.1, and the survey of [[watanabe2022recent]], which states it in Section 2 with the sample of a learning problem; the two state the same objects, in the notation of statistics and of learning theory respectively.

## Definition

The setup is built from two distributions and one rule. A prior on the parameters says what is believed before the data; the likelihood says how the data are generated at a given parameter; and Bayes' rule combines the two into the posterior.

![[Bayes rule]]

The prior and the likelihood together are the joint distribution of the parameters and the sample, by the product rule of probability: specifying $p(\theta)$ and $\mathbb{P}(S \mid \theta)$ is specifying the joint, and the posterior is its conditional ([[arbel2023primer]], Section 3.1). The normalizing constant of the rule is the marginal likelihood.

![[Posterior density of the parameters]]

![[Marginal likelihood]]

The marginal likelihood is the probability of the sample with the parameters drawn from the prior, so it compares models rather than fitting one ([[arbel2023primer]], Section 3.4: the model evidence "remains critical in model comparison and model selection, notably through Bayes factors"). Its logarithm, with a minus sign, is the [[Bayesian free energy]], and it is the quantity whose expansion in the number of samples the results of [[Singular learning theory]] compute.

The prediction of a Bayesian is not a parameter value. It is the likelihood at a new input averaged over the posterior.

![[Bayes predictive distribution]]

The average is over the whole posterior, and the spread it leaves around it is the model's uncertainty about which parameter generated the data; the source calls it epistemic uncertainty, in contrast to the noise in the labels, which more data cannot remove ([[arbel2023primer]], Sections 2.5 and 3.1). The [[Posterior predictive variance]] is that spread as a definition, and the framework of [[Bayesian deep learning]] is what a network's prior and likelihood look like when the parameters are the weights.

Two more objects complete the paradigm. The [[Conjugate prior]] is one for which the posterior stays in the same family as the prior, so the update is closed form and no approximation is needed; the review lists the Gaussian prior with the Gaussian likelihood first among the conjugate pairs ([[arbel2023primer]], Section 3.2). And the same rule applied to the model itself, rather than to its parameters, is [[Bayesian model selection]]: the posterior over models, whose normalizing constant for a uniform prior over the models is the marginal likelihood.

The paradigm says what the posterior is; it does not say how to compute it. For a model with many parameters both integrals are intractable — the marginal likelihood integrates over one dimension per parameter, and the predictive over the posterior — so the wiki carries approximations of each: the [[Laplace approximation]] and the [[Maximum a posteriori estimate]] for the posterior, and variational methods and sampling for the predictive ([[arbel2023primer]], Section 3.3; [[Bayesian deep learning]]). The [[Bayes-optimal estimator]] is the estimator that the paradigm itself defines: the average of the label over the posterior, whose error [[maillard2024bayes]] computes in a high-dimensional limit.

## Facts used in this wiki

Three facts are used elsewhere, and each is a statement of this page.

The posterior and its predictive are the two objects every Bayesian statement in this wiki is about. The wiki does not restate Bayes' rule on each page: pages that state a result about a posterior link to the notes above, and the results below assume them.

The marginal likelihood is the quantity the paradigm's model selection compares, and the free energy is its expansion. The expansion is the theorem below, which is what makes [[Singular learning theory]] possible: in a model whose parameters are not identifiable, half the parameter count is replaced by the [[Learning coefficient (definition)|learning coefficient]].

![[The Bayesian free energy expands with the learning coefficient in place of half the parameter count]]

The predictive distribution is the estimator of the paradigm, and its error has an exact asymptotic. The average generalization error of the [[Bayes predictive distribution]] of a singular model is the negative log likelihood at the truth plus the learning coefficient divided by the number of samples, to leading order ([[watanabe2022recent]], Section 5.3, Eq. (76)): the same coefficient that appears in the free energy above, and in place of the $p/(2n)$ that a regular model would give. The embedded result states the same coefficient without the term at the truth, which is the divergence form of the error the predictive distribution gives.

![[The average generalization error of the Bayes predictive distribution is the learning coefficient over the sample size]]

## Where it is used

The framework of [[Bayesian deep learning]] is this page applied to a network: the prior is over the weights, the likelihood over the labels, and the framework's two moves — reading a regularized objective as a negative log posterior, and predicting by averaging over the posterior — are the two integrals above. The [[Bayesian posterior over functions]] is the same posterior read as a distribution over functions rather than over parameters. [[Singular learning theory]] is the asymptotic theory of the free energy of a Bayesian model whose parameters are not identifiable, and the results above are its two theorems.

The setting is also read as a description of what an optimizer does rather than as a prescription. [[SGD as a Bayesian sampler]] is the hypothesis that stochastic gradient descent samples functions in proportion to their Bayesian posterior, and [[mingard2021sgd]] measure the agreement on classification benchmarks; [[In-context learning as Bayesian inference]] reads the prediction of a language model at inference time as implicit posterior inference over the tasks seen in pretraining. The framework of [[Minimum description length]] and the bounds of [[PAC-Bayes bounds]] are the other ways this wiki bounds what a learner can do with a sample: MDL ranks models by the code length of the sample under each, and PAC-Bayes bounds the risk of a posterior by its empirical risk and its divergence from a prior. The review notes that in the setting of exact Gibbs-posterior sampling, maximizing the marginal likelihood is equivalent to minimizing a PAC-Bayes bound ([[arbel2023primer]], Section 5.2.2).

![[Posterior predictive variance has no interpolation peak]]

The last result is a warning about what the posterior is not. In random features regression the expected width of the credible ball around the ridge predictor can be much wider than that predictor's risk, so the spread of the posterior is not a bound on the error; it is a statement about the model's uncertainty, and its relation to the true error is a question of its own.