---
type: paper
title: "Optimal regularization can mitigate double descent"
authors: [Preetum Nakkiran, Prayaag Venkat, Sham Kakade, Tengyu Ma]
year: 2021
venue: International Conference on Learning Representations (ICLR)
arxiv: "2003.01897"
summary: Proves that optimally tuned ridge regularization makes test risk monotone in certain linear models, and shows empirically that it mitigates double descent more generally.
review: draft
---

## What it shows

- For certain linear regression models with isotropic data, optimally tuned $\ell_2$ regularization achieves test performance that is monotone as either the sample size or the model size grows.
- Empirically, optimally tuned $\ell_2$ regularization can mitigate [[double descent]] in more general models, including neural networks.

## Limits

The theorem covers specific linear models with isotropic data. The statement for neural networks is empirical.
