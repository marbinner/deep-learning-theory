---
type: paper
title: "On the Convergence of Adam and Beyond"
authors: [Sashank J. Reddi, Satyen Kale, Sanjiv Kumar]
year: 2018
venue: "International Conference on Learning Representations (ICLR) 2018"
arxiv: "1904.09237"
summary: "Shows that Adam and RMSprop can fail to converge to the optimum even on one-dimensional convex problems, identifies the flaw in the convergence proof of Kingma and Ba, and proposes AMSGrad, which carries a regret bound."
review: draft
---

## What it shows

- Gives an explicit sequence of one-dimensional linear convex functions on which [[Adam]] — and RMSprop, Adam with any positive constant in the denominator, and Adam for any decay rates with the first below the square root of the second — has non-zero average regret, in the online setting (Theorems 1, 2 and 6), where the iterate converges to the worst point of the feasible set, and in the stochastic setting (Theorem 3), where Adam does not converge to the optimal solution.
- Identifies the quantity whose sign breaks the convergence proof of [[kingma2015adam]]: the change of the inverse learning rate of an exponential moving average method can be negative, and the previous proof wrongly assumed it positive semi-definite (Appendix D).
- Proposes AMSGrad, which normalizes by the largest second-moment estimate seen so far, and proves a regret bound of order the square root of the number of steps for it on online convex problems with a feasible set of bounded diameter and bounded gradients (Theorem 4, Corollary 1), and a matching bound for the variant AdamNc (Theorem 5).
- Shows empirically that on logistic regression, a one-hidden-layer network on MNIST and Cifarnet on CIFAR-10, AMSGrad matches or beats Adam (Section 5).

## Limits

- The convergence and non-convergence results are for convex problems: the online setting and the stochastic convex setting. The experiments with neural networks are empirical and carry no theorem.
- The regret bound of AMSGrad needs a step size decaying as the inverse square root of the step number and a decreasing schedule for the first-moment decay rate in the proof, although the algorithm is usually run with that rate held constant.
- The non-convergence examples hold the two decay rates constant; the paper states that its analysis extends to a decreasing first-moment rate because the critical parameter is the second one, bounded away from 1.