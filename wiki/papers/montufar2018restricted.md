---
type: paper
title: "Restricted Boltzmann Machines: Introduction and Review"
authors: [Guido Montúfar]
year: 2018
venue: "Information Geometry and Its Applications (Springer Proceedings in Mathematics & Statistics 252), 75-115"
arxiv: "1806.07066"
doi: 10.1007/978-3-319-97798-0_4
summary: A survey of the mathematics of restricted Boltzmann machines, from the geometry of the representable distributions to the number of hidden units needed to approximate any distribution.
review: draft
---

## What it shows

- Defines the Boltzmann machine and the restricted Boltzmann machine as probability models, views the RBM as a product of experts, as a Hadamard product of non-negative tensors of rank at most two, and as a superposition of soft-plus units, and describes training by maximum likelihood, contrastive divergence, natural gradient and EM (Sections 2–4).
- States that the model with $n$ visible and $m$ hidden binary units has dimension $\min\{2^{n}-1,(n+1)(m+1)-1\}$, attributing the proof to Montúfar and Morton (2017) (Theorem 5.1).
- States that every distribution on $\{0,1\}^{n}$ is approximated arbitrarily well by the model with $n$ visible and $m$ hidden units when $m$ is at least $\min\{2^{n-1}-1,\frac{2(\log(n-1)+1)}{n+1}(2^{n}-(n+1)-1)+1\}$, attributing the result to Montúfar and Rauh (2017) (Corollary 3), and gives the parameter-counting lower bound $m\geq 2^{n}/(n+1)-1$ (Proposition 1).
- States an upper bound on the Kullback–Leibler divergence from any distribution on $\{0,1\}^{n}$ to the model with $n$ visible and $m$ hidden units, in terms of $n$ and $m$ (Theorem 7.2), and notes that the bound is tight for the model with three visible and two hidden units (Theorem 7.3).
- Gives the exact semi-algebraic description of the model with three visible and two hidden units as a union of six sets, each described by two determinant inequalities (Theorem 8.1), and reports that this model contains the no-three-way interaction model but not the full interaction model.
- Collects open problems, among them the smallest number of hidden units for which an RBM is a universal approximator, which is open for $n=4$ with bounds $3\leq m\leq 6$ (Section 9).

## Limits

- The paper is a review: several of the results it states are proved elsewhere, and the review gives the attribution but not the proofs.
- It analyses the representable distributions, not the distributions that training finds: it says that the log-likelihood of a model with hidden units is in general non-concave and that gradient methods and contrastive divergence may reach critical points or locally optimal solutions (Section 4).