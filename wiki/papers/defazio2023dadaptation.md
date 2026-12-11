---
type: paper
title: "Learning-Rate-Free Learning by D-Adaptation"
authors: [Aaron Defazio, Konstantin Mishchenko]
year: 2023
arxiv: "2301.07733"
summary: Introduces D-Adaptation, which sets the step size of a convex optimization method from a growing lower bound on the distance from the start to a minimizer, and attains the optimal rate without a grid search; an arXiv preprint.
review: draft
---

## What it shows

- Introduces [[D-Adaptation]], which maintains and increases a lower bound on the distance from the starting point to a minimizer and uses it in place of the unknown distance in the AdaGrad step size (Algorithm 1, Section 2).
- Proves that dual averaging with D-Adaptation reaches the optimal rate of the subgradient method asymptotically without knowing the distance to the solution, and that its non-asymptotic bound is worse only by a logarithmic factor in the ratio of the distance to the initial bound (Theorems 1 and 2).
- Gives D-Adapted variants of gradient descent, coordinate-wise AdaGrad, SGD and Adam (Algorithms 2 to 5), and reports experiments on convex logistic regression, image classification, machine translation, masked and autoregressive language modelling, object detection, vision transformers, MRI reconstruction and recommendation (Section 7).

## Limits

- The convergence theory is for a convex Lipschitz objective in the deterministic setting. The paper states that it does not directly support the stochastic versions it runs in the experiments (Section 4.2 and Section 6).
- The method needs an initial lower bound on the distance to the solution. The paper argues that this bound is not a hyperparameter to tune, since the rate does not depend on it asymptotically, and reports no dependence of the final loss on it on the convex problems (Section 7.10).
- The paper reports one negative result: on vision transformers D-Adaptation underperforms the hand-tuned baseline learning rate (Section 7.7).
