---
type: paper
title: "Double trouble in double descent: bias and variance(s) in the lazy regime"
authors: [Stéphane d'Ascoli, Maria Refinetti, Giulio Biroli, Florent Krzakala]
year: 2020
venue: International Conference on Machine Learning (ICML)
arxiv: "2003.01054"
summary: Decomposes the test error of random features regression into bias and three variances, and shows that label noise and initialization variance produce the double descent peak.
review: draft
---

## What it shows

- Obtains an asymptotic expression for the bias-variance decomposition of the test error of random features regression (the [[random features model]]).
- The bias has a phase transition at the interpolation threshold and remains constant beyond it.
- Separates the variances due to the sampling of the dataset, to the additive label noise, and to the initialization of the weights. The latter two produce the peak at the interpolation threshold and the decay of test error with overparameterization, which is [[double descent]].
- Ensemble-averaging independently initialized estimators suppresses these variances. In the limit of infinitely many estimators the test error remains constant beyond the interpolation threshold.

## Limits

The analytical results come from the replica method, which the authors describe as heuristic and non-rigorous; they check the predictions against numerical simulations.
