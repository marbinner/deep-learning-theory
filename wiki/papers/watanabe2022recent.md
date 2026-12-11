---
type: paper
title: "Recent Advances in Algebraic Geometry and Bayesian Statistics"
authors: [Sumio Watanabe]
year: 2022
venue: "Information Geometry 7(S1): 187-209"
arxiv: "2211.10049"
doi: 10.1007/s41884-022-00083-9
summary: Reviews singular learning theory, in which the real log canonical threshold replaces half the parameter count in the Bayesian free energy and in the generalization error.
review: draft
---

## What it shows

- Sets out the two mathematical difficulties of a nonidentifiable model: the set of parameters whose Kullback–Leibler divergence from the truth vanishes is an analytic set with singularities, so that the divergence is not quadratic near it, and the empirical process that the likelihood defines is not well defined on that set (Section 1).
- States Hironaka's resolution theorem, which gives a proper analytic map from a manifold to the parameter space on which the divergence is a product of powers of coordinates and the prior times the Jacobian is a positive analytic function times a monomial, and defines the real log canonical threshold and the multiplicity as birational invariants of that normal form (Section 3, Eqs. (28), (29), (31), (32)).
- Derives the volume of the parameters whose divergence is below a tolerance as proportional to the tolerance raised to the real log canonical threshold, up to a power of its logarithm, so that the threshold is the exponent of that volume (Section 4.1, Eq. (36)).
- Derives the asymptotic free energy of a singular model as the sample loss at a true parameter times the sample size, plus the threshold times the logarithm of the sample size, minus the multiplicity minus one times the logarithm of the logarithm of the sample size, plus a random variable that converges in distribution (Section 5.2, Eqs. (52), (53)).
- Derives the average generalization loss of the Bayes predictive distribution as the loss of the truth plus the threshold over the sample size, and the same coefficient for the leave-one-out cross validation and the widely applicable information criterion (Section 5.3, Eqs. (76), (78), (79)), together with the two formulas that join the generalization loss to each of the two estimators (Eqs. (80), (81)).
- Reports the properties of the threshold that make it computable in examples: if the prior is positive at a true parameter it is half the parameter count in a regular model, and strictly below half the parameter count when the Hessian of the loss vanishes there; and it adds over a sum of divergences and takes the minimum over a product (Section 3).

## Limits

The paper is a review: it states the theorems and attributes them to Watanabe (2009, 2018), and its proofs are in those books and in the papers it cites. Its results are for Bayesian inference, and it distinguishes them from those about the maximum likelihood estimator, which it says obtains a smaller training loss and a larger loss at the truth (Section 4.2). It states that the case in which the truth is neither realizable nor regular, so that the relatively finite variance condition fails, has a different free energy and is treated elsewhere (Section 4.2), and that the variational free energy has a different coefficient of the logarithm than the Bayesian one (Section 5.2).
