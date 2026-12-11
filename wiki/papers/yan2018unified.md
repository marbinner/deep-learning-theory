---
type: paper
title: "A Unified Analysis of Stochastic Momentum Methods for Deep Learning"
authors: [Yan Yan, Tianbao Yang, Zhe Li, Qihang Lin, Yi Yang]
year: 2018
venue: "IJCAI 2018, pp. 2955-2961"
arxiv: "1808.10396"
summary: Defines stochastic heavy ball and stochastic Nesterov accelerated gradient, unifies them with stochastic gradient descent, and bounds their convergence and generalization on non-convex smooth losses.
review: draft
---

## What it shows

- Defines stochastic heavy ball (SHB) and stochastic Nesterov accelerated gradient (SNAG), giving SNAG both as a two-step update and as the equivalent velocity update whose gradient is taken at the extrapolated point (Section 3.2, Eqs. (5)-(8)).
- Unifies the three methods as a stochastic unified momentum (SUM) method with one parameter, and shows that three values of that parameter give SHB, SNAG and stochastic gradient descent (Section 4, Eq. (10) and Proposition 1).
- Proves for a non-convex smooth objective with a bounded gradient and bounded gradient variance that SUM reaches an expected squared gradient norm of order one over the square root of the number of iterations, and gives a second bound with a step size chosen per method (Theorems 1 and 2).
- Shows by a uniform-stability argument that SHB and SNAG are more stable than stochastic gradient descent, so their generalization error is potentially smaller (Section 5.2, Proposition 3).
- Reports on CIFAR-10 and CIFAR-100 with a network of three convolutional and two fully connected layers that the three methods converge at similar training rates, that SNAG and SHB have a smaller gap between training and test error than stochastic gradient descent, and that on CIFAR-100 SNAG has the best test error of the three (Section 6, Figures 1-3).

## Limits

- The convergence bounds are for the squared norm of the gradient of a smooth non-convex objective, under a bounded gradient and a bounded variance of the stochastic gradient; they do not show convergence to a global minimum.
- The paper reports that SHB and SNAG have no advantage over stochastic gradient descent in the convergence of the training objective; the advantage it finds is in stability and generalization.
- The experiments use one convolutional network, two datasets and a fixed momentum constant of 0.9; the paper does not vary the architecture or the momentum constant.
