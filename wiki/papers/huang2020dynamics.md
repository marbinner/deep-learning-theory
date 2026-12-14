---
type: paper
title: "Dynamics of Deep Neural Networks and Neural Tangent Hierarchy"
authors: ["Jiaoyang Huang", "Horng-Tzer Yau"]
year: 2020
venue: "Proceedings of the 37th International Conference on Machine Learning, PMLR 119, pp. 4542–4551"
arxiv: "1909.08156"
summary: "Derives a hierarchy of higher-order kernels describing finite-width training and bounds the error from truncating that hierarchy under conditions on the data, activation, initialization and time interval."
review: draft
---

## What it shows

- In the fully connected model of Section 2, the evolution of the [[Neural tangent kernel]] involves a third-order kernel. Repeating the differentiation produces the neural tangent hierarchy.
- Equation (2.7) of the arXiv version keeps the highest retained kernel fixed at initialization and evolves the lower levels. Theorem 2.6 gives error estimates for even truncation orders under Assumptions 2.1 and 2.2 and a lower bound on the initial kernel's smallest eigenvalue.

## Limits

The estimates depend on width, sample size and training horizon. The initial higher-order kernels are functions of several inputs. Observing successive time derivatives of one training trajectory supplies a different kind of information.
