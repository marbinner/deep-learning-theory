---
type: paper
title: "On the Convergence of Adam and Beyond"
authors: ["Sashank J. Reddi", "Satyen Kale", "Sanjiv Kumar"]
year: 2018
venue: "International Conference on Learning Representations (ICLR)"
arxiv: "1904.09237"
summary: Shows that Adam and RMSProp fail to converge on simple convex problems, identifies the exponential moving average of squared gradients as the cause, and proposes AMSGrad, which keeps the largest past average.
review: draft
---

## What it shows

> [!notation]
> - $\beta_1$, $\beta_2$ — the exponential decay rates of the first and second moment estimates of [[Adam]]; the sources write them `${\beta}_{1}$` and `${\beta}_{2}$`.
> - $T$ — the number of steps of the optimization.

- **A general framework of adaptive methods** (Section 2, Algorithm 1): an adaptive method picks, at every step, a direction and a diagonal preconditioner built from the gradients seen so far, and takes a step in the preconditioned direction; SGD, Adagrad and Adam are instances of it, differing in the two averaging rules.
- **Adam does not always converge** (Theorems 1-3, Section 3): there is an online convex problem, with linear loss functions on an interval, on which Adam's average regret does not go to zero; the same holds for any constant decay rates $\beta_1, \beta_2$ with $\beta_1 < \sqrt{\beta_2}$, and for a stochastic convex problem. The example has gradients that are large once every three steps and small the other two steps, and the exponential moving average lets the frequent small gradients dominate.
- **AMSGrad** (Algorithm 2, Theorems 4-5, Section 4): keeping the running maximum of the second-moment average restores convergence, with a data-dependent regret bound that grows like the square root of the number of steps in the worst case, and better than the bound of SGD when the gradients are sparse or small.
- **The step size and the decay rates matter** (Section 3, remarks): the examples use constant step size and constant decay rates; the authors note that their examples can be extended to decreasing $\beta_1$ as long as $\beta_2$ stays bounded away from one, and that the critical parameter is $\beta_2$.

## Limits

- The non-convergence examples are online convex constructions; the authors say they are "carefully constructed to demonstrate the problems in Adam" while "not unrealistic to imagine scenarios where such an issue can at the very least slow down convergence". [[zhang2022adamconverge]] later shows that with the problem fixed before the hyperparameters, as in practice, Adam converges for large $\beta_2$.
- The empirical study of AMSGrad is on synthetic problems, logistic regression and small neural networks; the paper reports that it performs similarly to or better than Adam on them.
