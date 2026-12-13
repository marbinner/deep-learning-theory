---
type: assumption
summary: Training the regularized flow on MNIST and CIFAR10 uses a fixed-grid four-stage Runge-Kutta solver of step size 0.25 during training, while the reference implementation needs the adaptive Runge-Kutta 4(5) solver.
axis: algorithm
source: "[[finlay2020train]]"
locator: "Section 6"
review: draft
---

During training on MNIST and CIFAR10, the regularized flow is solved with a fixed-grid four-stage Runge-Kutta solver of step size $0.25$; the reference implementation of FFJORD needs the adaptive Runge-Kutta 4(5) solver with error tolerance $10^{-5}$, and less accurate solvers give it numerically unstable training dynamics.

```quote
We have found that using less accurate solvers on the reference implementation of FFJORD results in numerically unstable training dynamics. In contrast, a simple fixed-grid four stage Runge-Kutta solver suffices for RNODE during training on MNIST and CIFAR10, using a step size of $0.25$.
```

## Remarks

- The condition is what the source reports for MNIST and CIFAR10; on the two larger datasets, CelebA-HQ and ImageNet, training uses the adaptive Runge-Kutta 4(5) solver (Section 6).
- The step size was chosen by a heuristic of starting at $0.5$ and halving until the discrete dynamics were stable and achieved good performance (Section 6).