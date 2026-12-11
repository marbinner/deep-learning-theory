---
type: paper
title: "Identifiability of latent-variable and structural-equation models: from linear to nonlinear"
authors: [Aapo Hyvärinen, Ilyes Khemakhem, Ricardo Monti]
year: 2024
venue: "Annals of the Institute of Statistical Mathematics 76:1–33"
arxiv: "2302.02672"
doi: 10.1007/s10463-023-00884-4
summary: An invited review of identifiability in latent-variable and structural-equation models, from linear ICA to nonlinear ICA with temporal or auxiliary structure.
review: draft
---

## What it shows

- Defines identifiability of a probabilistic model as injectivity of the map from the parameter to the distribution of the observations, and notes that identifiability is a property of the model and not of an estimation method.
- Reviews linear ICA: with non-Gaussian independent components, the mixing matrix is determined up to a permutation and a scaling of the components, and Theorem 1 gives a short proof under the assumption that the observed variables are also mutually independent.
- Explains why nonlinear ICA with independent and identically distributed data is not identifiable: for any two variables one can construct a function of them that is independent of the first, so independence alone does not single out the true components.
- Reviews the assumptions that restore identifiability in nonlinear ICA, including temporal dependence, non-stationarity, and an observed auxiliary variable that modulates the distributions of the components.

## Limits

The review states results proved elsewhere; its own Theorem 1 is a simple proof of linear ICA under assumptions that are stronger than the classical ones, as the paper says. It is a survey, so a claim taken from it is best checked against the paper it reviews.
