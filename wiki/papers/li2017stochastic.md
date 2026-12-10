---
type: paper
title: "Stochastic Modified Equations and Adaptive Stochastic Gradient Algorithms"
authors: [Qianxiao Li, Cheng Tai, Weinan E]
year: 2017
venue: "International Conference on Machine Learning (ICML) 2017, PMLR 70:2101-2110"
arxiv: "1511.06251"
summary: Introduces stochastic modified equations, proves that they approximate the distribution of SGD to first and second order in the learning rate, and derives adaptive learning-rate and momentum policies.
review: draft
---

## What it shows

- Defines the stochastic modified equation (SME) of a stochastic gradient algorithm and the order of a weak approximation, and proves that the order-one and order-two SMEs approximate the distributions of the SGD iterates to that order in the learning rate over a fixed time interval (Definition 1, Theorem 1, Appendix C).
- Solves the second-order SME of SGD on a one-dimensional quadratic example exactly: it is an Ornstein–Uhlenbeck process whose mean decays to the optimum and whose variance rises to a positive limit, with an explicit time at which descent gives way to fluctuations (Section 3.1, Appendix D.1).
- Expands the SME in powers of the square root of the learning rate and obtains a Gaussian approximation whose mean solves gradient flow and whose covariance solves a linear equation driven by the gradient noise covariance (Section 3.2, Appendix B.6).
- Uses the first-order SME and optimal control to derive feedback policies for the learning rate and the momentum parameter, and reports that the resulting algorithms are robust to the choice of learning rate on MNIST and CIFAR-10 (Sections 4.1 and 4.2, Table 1).

## Limits

- The approximation is proved for a fixed terminal time and as the learning rate goes to zero; the paper says it does not prove that it holds for a fixed learning rate and arbitrary time, and that counterexamples can be constructed (Remark 3).
- The theorem requires the objective and its per-example terms to have Lipschitz gradients, derivatives up to order seven of polynomial growth, and gradients growing at most linearly; the paper says the growth condition may be too strong for objectives that grow faster than quadratically, although its numerical example converges without it (Remarks 5 and 6, Figure 7).
- The adaptive policies are derived for a one-dimensional quadratic or under a local diagonal-quadratic approximation, and are evaluated on small networks and datasets; the paper does not prove that the controlled algorithms improve test accuracy in general.
