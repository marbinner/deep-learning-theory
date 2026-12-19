---
type: assumption
summary: The network is trained by one of three optimizers, stochastic gradient descent with momentum, Adam or L-BFGS, each run using one of the three.
axis: algorithm
source: "[[zhu2021geometric]]"
locator: "Section 4.1"
implies: ["[[Stochastic gradient descent with momentum]]", "[[Adam]]"]
review: draft
---

Each run trains the network by one of three optimizers: stochastic gradient descent with momentum $0.9$, the [[Adam]] optimizer, or L-BFGS, the limited-memory quasi-Newton method of memory size $10$ that the source runs in its default version. The optimizer is fixed for the whole run.

```quote
We show different types of training methods (e.g., SGD, Adam, and LBFGS) all achieve $\mathcal{NC}$ during the terminal phase of training. [...] We train the network for 200 epochs with three distinct optimizers: two first-order methods (SGD and Adam) and one second-order method (LBFGS). In particular, we use SGD with momentum $0.9$, Adam with $\beta_{1}=0.9,\beta_{2}=0.999$, and LBFGS with a memory size of $10$.
```

## Remarks

- L-BFGS has no note of this wiki; the source runs the default version of PyTorch, and the source's own footnote notes that other variants of quasi-Newton methods may give different or better generalization performance (line 474). A statement that names this condition covers SGD, Adam and this one L-BFGS setting, not every quasi-Newton method.
- The condition is the triple of optimizers the source compares; it says nothing about the learning rates, the schedule or the loss of each run.