---
type: paper
title: "Efficient BackProp"
authors: [Yann LeCun, Léon Bottou, Genevieve B. Orr, Klaus-Robert Müller]
year: 1998
venue: "Neural Networks: Tricks of the Trade, Lecture Notes in Computer Science 1524, Springer, pp. 9-50"
doi: 10.1007/3-540-49430-8_2
url: "http://yann.lecun.com/exdb/publis/pdf/lecun-98b.pdf"
summary: A chapter on training multilayer networks with backpropagation that gives practical tricks for speeding and stabilizing training, analyzes gradient descent, and argues that classical second-order methods are impractical for large networks.
aliases: ["LeCun et al. 1998"]
review: draft
---

## What it shows

- The chapter collects practical tricks for backpropagation: present the examples in a shuffled order, centre and normalize the inputs, use a symmetric sigmoid, set the target values inside the sigmoid's range, initialize the weights with mean zero and standard deviation one over the square root of the fan-in, and choose the learning rate from the curvature (Sections 4.1 to 4.7).
- It derives the weight initialization from the requirement that a unit's weighted sum of inputs that are uncorrelated with variance one has variance one, which gives a standard deviation of $m^{-1/2}$ with $m$ the fan-in (Section 4.6, Eqs. (14) to (16)).
- It analyzes gradient descent on a quadratic objective and shows that convergence needs a learning rate below $2/\lambda_{\max}$, with the fastest convergence at $1/\lambda_{\max}$ (Section 5.1, Eqs. (38) and (39)).
- It argues that the classical second-order methods — Newton's method, conjugate gradient, quasi-Newton, Gauss-Newton and Levenberg-Marquardt — are impractical for large networks, and describes cheaper approximations that use the diagonal of the Hessian or a product of the Hessian with a vector (Sections 6 to 9).
- Its conclusion recommends stochastic gradient descent with careful tuning, or the stochastic diagonal Levenberg-Marquardt method, for large redundant classification sets, and conjugate gradient for smaller sets or regression (Section 10).

## Limits

- The recommendations are heuristics and analyses of quadratic or nearly quadratic objectives, not guarantees for a multilayer network: the chapter says that the nonlinear dynamics of stochastic gradient descent, particularly as it pertains to generalization, is still far from being well understood (Section 10).
- The weight initialization is derived under the assumptions that the training set has been normalized and that the recommended sigmoid is used, and it fixes the mean and the standard deviation of the weights, not the shape of their distribution (Section 4.6).
