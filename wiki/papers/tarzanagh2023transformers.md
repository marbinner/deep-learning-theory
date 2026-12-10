---
type: paper
title: "Transformers as Support Vector Machines"
authors: [Davoud Ataee Tarzanagh, Yingcong Li, Christos Thrampoulidis, Samet Oymak]
year: 2023
arxiv: "2308.16898"
summary: "Shows that gradient descent on a one-layer self-attention layer with a linear head separates the optimal tokens of each sequence from the rest with a maximal margin, and that the parameterization decides which norm the limit minimizes."
review: draft
---

## What it shows

- A one-layer self-attention or cross-attention layer with a linear prediction head, trained on separable data with a strictly decreasing loss, converges in direction to the solution of a hard-margin support vector machine problem that separates the optimal token of each sequence from the other tokens.
- The parameterization decides the norm that the limit minimizes: training the attention matrix directly gives the Frobenius norm, and training the key-query pair gives the nuclear norm of their product, a low-rank bias.
- The analysis extends from the regularized path to gradient descent itself: under conditions on the initialization and on the dimension, the iterates converge globally to the max-margin direction, and otherwise to locally-optimal directions characterized by a support set of tokens.

## Limits

- The results are for a one-layer attention model with a fixed linear head and separable data; the paper extends the regularized-path results to sequential and causal predictions, and states that its treatment of nonlinear heads is an initial approach whose comprehensive investigation it leaves to future work.
- The max-margin solution is in general not unique; the global convergence analysis covers two settings and states a conjecture for the general overparameterized case.
- The theory is about the direction of the iterates, not the learned function's accuracy on natural data.