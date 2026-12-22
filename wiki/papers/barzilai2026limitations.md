---
type: paper
title: "Limitations of SGD for Multi-Index Models Beyond Statistical Queries"
authors: ["Daniel Barzilai", "Ohad Shamir"]
year: 2026
venue: "Conference on Learning Theory (COLT 2026)"
arxiv: "2602.05704"
summary: "Lower bounds on the number of steps of plain one-pass SGD on targets of a few hidden directions, proved for the noise that SGD really has and not for the noise of statistical queries."
review: draft
---

## What it shows

- **Theorem 2**: if the population gradient is small whenever the weights have a small component in the subspace of the target, SGD on fresh Gaussian examples keeps this component small for a number of steps that the theorem gives.
- **Theorem 5**: for a two-layer network, the correlation loss and a target of one hidden direction with information exponent $\kappa$, plain SGD makes no progress for about $d^{\kappa-1}$ steps up to logarithms, at any width that is polynomial in the dimension ([[Plain SGD on the correlation loss makes no progress for about d to the information exponent minus one steps, at any polynomial width]]).
- **Theorem 6**: a bound of the same kind for targets of several directions and general predictors, which include deep networks.

## Limits

- The logarithmic factors, which contain the width, are not worked out. So the bounds do not say how much a larger width shortens the search.
- The learning rate is at most of the order $d^{-1/2}$ up to logarithms, and it is constant.
- The bounds are for plain SGD on fresh examples. They do not cover reused batches or a change of the labels, as the paper says.

> [!notation]
> - $\kappa$ — the information exponent of the target.
