---
type: paper
title: "The Implicit Bias of Gradient Descent on Separable Data"
authors: [Daniel Soudry, Elad Hoffer, Mor Shpigel Nacson, Suriya Gunasekar, Nathan Srebro]
year: 2018
venue: Journal of Machine Learning Research 19(70), 1–57
arxiv: "1710.10345"
summary: Proves that gradient descent on a separable classification problem with an exponential-tail loss converges in direction to the maximum-margin separator, and characterizes how slowly.
review: draft
---

## What it shows

- For linearly separable data and a smooth, strictly decreasing loss with an exponential tail, such as the logistic or exponential loss, gradient descent from any starting point converges in direction to the $L_2$ maximum-margin solution of the hard-margin support vector machine.
- The iterates grow as $\hat w \log t + \rho_t$, with a residual $\rho_t$ of size $O(\log\log t)$, and for almost every dataset the residual is bounded.
- The direction converges only logarithmically in the number of steps, while the training loss falls as $O(1/t)$.
- Extends the result to multi-class cross-entropy, to training one weight layer of a deep network when the activation signs stop switching, and to other losses with an exponential tail.

> [!notation]
> - $\rho_t$ — the residual of the iterates from $\hat w \log t$.

## Limits

The results concern linear predictors, or one weight layer of a network in a restricted setting. They do not characterize the bias for a general deep network. The multi-class result assumes that an additional equation has a solution, an assumption added in a later revision of the paper.
