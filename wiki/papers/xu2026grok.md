---
type: paper
title: "To Grok Grokking: Provable Grokking in Ridge Regression"
authors: [Mingyue Xu, Gal Vardi, Itay Safran]
year: 2026
venue: arXiv preprint (accepted to the International Conference on Machine Learning (ICML) 2026)
arxiv: "2601.19791"
summary: Proves the whole course of grokking for ridge regression trained by gradient descent, from an early fit over a long phase of poor generalization to a small test error, with bounds on the delay in terms of the hyperparameters.
review: draft
---

## What it shows

- For a model that is linear in fixed features and has many more features than examples, gradient descent with a small weight decay fits the training set early, has a large test error for a time of at least the order of the inverse weight decay, and in the end reaches a small test error (Theorem 4.2).
- For the target zero, upper and lower bounds hold at every step: the training loss falls at a rate that hardly depends on a small weight decay, and the test loss at a rate that the weight decay sets (Theorem 4.1).
- In simulations of ridge regression the times of the fit and of the generalization depend on the weight decay, the number of examples, the number of features and the scale of the start as the bounds say (Section 5.1, Figure 2).
- A two-layer ReLU network with trained layers and the target zero shows the same dependence qualitatively (Section 5.3, Figure 4).

## Limits

The labels have no noise and are a linear function of the features. The authors leave noisy labels open, and also a proof of grokking by a passage from lazy to feature learning (Section 6). The result on networks is from simulations.
