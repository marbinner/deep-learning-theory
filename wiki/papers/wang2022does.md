---
type: paper
title: "Does Momentum Change the Implicit Regularization on Separable Data?"
authors: ["Bohan Wang", "Qi Meng", "Huishuai Zhang", "Ruoyu Sun", "Wei Chen", "Zhi-ming Ma", "Tie-Yan Liu"]
year: 2022
venue: ""
arxiv: "2110.03891"
summary: Shows that on separable linear classification with an exponential-tailed smooth loss, momentum gradient descent and its stochastic and adaptive variants converge to the same L2 maximum-margin direction as gradient descent.
review: draft
---

## What it shows

- On linearly separable data with a linear classifier and an exponential-tailed loss that is locally smooth, gradient descent with a constant momentum parameter in $[0,1)$ and a constant step size below an explicit bound converges in direction to the $\ell_2$ maximum-margin solution, with the parameter difference from $\log(t)$ times the maximum-margin vector bounded (Theorem 2).
- The same direction is reached by stochastic gradient descent with momentum under global smoothness and a step-size bound (Theorem 3), by deterministic Adam under local smoothness and small step size (Theorem 4), and by stochastic RMSProp with decaying learning rate (Theorem 5); the paper leaves stochastic Adam with momentum to future work.
- The proof constructs Lyapunov-style potential functions for the loss dynamics and then shows a bounded residual between the iterates and a scaled maximum-margin solution.
- Experiments on synthetic separable data and on neural networks classifying MNIST report that momentum variants approach the same direction as their momentum-free counterparts; the paper notes that extending the theory to deep networks is open.

## Limits

The theorem is for a linear predictor and binary classification with separable data; the step size and, for the stochastic variants, the batch size, momentum, and smoothness enter the constants of the bounds. The paper states that momentum changes the convergence rate but not the asymptotic direction in this setting, and that its techniques do not apply directly to homogeneous neural networks because they rely on the specific gradient structure of the linear model. The discussion of generalization remains qualitative.
