---
type: paper
title: "A Primer on Bayesian Neural Networks: Review and Debates"
authors: [Julyan Arbel, Konstantinos Pitas, Mariia Vladimirova, Vincent Fortuin]
year: 2026
venue: "Statistical Science 41(2): 316-353"
arxiv: "2309.16314"
doi: "10.1214/24-sts969"
summary: "Sets out the Bayesian paradigm and its formulas, reviews priors, approximate inference by variational methods, Laplace and sampling, and the debates about Bayesian neural networks."
review: draft
---

## What it shows

- Sets out the Bayesian paradigm in Section 3.1: the joint distribution of the parameters and the data as the product of the prior and the likelihood, Bayes' rule for the posterior, the marginal likelihood as its normalizing constant, and the prior and posterior predictive distributions as averages of the likelihood over the prior and over the posterior.
- Reviews priors in Section 3.2: conjugate pairs and the exponential family, objective priors such as Jeffreys' prior and improper priors that are valid once the posterior they give is proper, and the difficulty of encoding beliefs in high-dimensional models.
- Reviews computational methods in Section 3.3: variational inference and its evidence lower bound, the Laplace approximation at a local maximum of the log posterior, and Markov chain Monte Carlo sampling, with its asymptotic exactness and its mixing cost.
- Reviews Bayesian model selection in Section 3.4: the posterior over models, the marginal likelihood of a model as the probability of generating the data from parameters drawn from the prior, Bayes factors, and type 2 maximum likelihood.
- Surveys the debates about Bayesian neural networks in Sections 5 and 6, including what a prior over the weights of a network should be and whether the uncertainty the posterior gives is the uncertainty a practitioner wants.

## Limits

- It is a review and a primer: it states no theorem of its own, and its statements about the paradigm are the standard ones it cites from the literature.
- Its treatment of Bayesian neural networks is a review of debates it describes as sometimes controversial and not resolved, remaining open for discussion (Sections 5 and 6).
