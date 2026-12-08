---
type: paper
title: "What Can Transformers Learn In-Context? A Case Study of Simple Function Classes"
authors: [Shivam Garg, Dimitris Tsipras, Percy Liang, Gregory Valiant]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022), 30583–30598"
arxiv: "2208.01066"
doi: 10.52202/068431-2217
summary: Trains transformers from scratch to in-context learn linear functions and other function classes, finding performance comparable to least squares and robustness to distribution shift.
review: draft
---

## What it shows

- Defines in-context learning of a function class: a model predicts $f(x_{\text{query}})$ from a prompt of input-output examples, without parameter updates.
- Trains a 12-layer transformer from scratch on prompts from 20-dimensional linear functions with isotropic Gaussian inputs and weights. The trained model predicts as well as the minimum-norm least squares estimator of $w$ from the in-context examples, at every number of examples.
- Argues that memorization of training prompts or weight vectors cannot explain the performance: prompts lie in a high-dimensional space, and a model trained on only 10,000 distinct weight vectors still predicts far better than the best of those vectors would.
- Evaluates prompts that differ from training: skewed input covariance, a low-dimensional input subspace, noisy outputs, different orthants for the examples and the query, scaled inputs or weights, a query orthogonal to the examples, and a query equal to an example. Performance degrades but often stays close to least squares.
- Trains transformers on 3-sparse linear functions, depth-4 decision trees and two-layer ReLU networks with 100 hidden units, with performance comparable to Lasso, better than greedy tree learning and boosting, and comparable to a two-layer network trained on the examples by gradient descent.

## Limits

Everything is empirical, at 20 dimensions for the main experiments and at 10, 30, 40 and 50 dimensions in the capacity study, with models of at most 9.5 million parameters trained for a fixed budget. The paper says that how far the results carry to large language models is open. It does not identify the algorithm that the trained transformer implements.
