---
type: paper
title: "Benign overfitting in linear regression"
authors: [Peter L. Bartlett, Philip M. Long, Gábor Lugosi, Alexander Tsigler]
year: 2020
venue: Proceedings of the National Academy of Sciences 117(48), 30063–30070
arxiv: "1906.11300"
doi: 10.1073/pnas.1907378117
summary: Characterizes the linear regression problems in which the minimum-norm interpolant of noisy data still predicts nearly optimally.
review: draft
---

## What it shows

- Characterizes the linear regression problems for which the minimum-norm interpolating prediction rule has near-optimal prediction accuracy. The characterization is in terms of two notions of the effective rank of the data covariance.
- [[Overparameterization]] is essential for [[benign overfitting]] in this setting: the number of directions in parameter space that are unimportant for prediction must significantly exceed the sample size.
- Finite dimension matters. The interpolant approaches the best possible accuracy for a much narrower range of covariance properties when the data lie in an infinite-dimensional space than when they lie in a finite-dimensional space whose dimension grows faster than the sample size.

## Limits

The setting is linear regression. The paper motivates the question by deep networks but does not treat them.
