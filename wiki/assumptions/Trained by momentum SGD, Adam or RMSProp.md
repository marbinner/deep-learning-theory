---
type: assumption
summary: The models are trained by one of three optimizers studied together, momentum SGD, Adam and RMSProp, each with its own learning rate and penalty.
axis: algorithm
source: "[[jiang2020fantastic]]"
locator: "Section 4.4 and Appendix A.3"
review: draft
---

The models are trained by one of momentum SGD, Adam and RMSProp. The three are studied as a single hyperparameter of the experiment, each with its own grid of initial learning rates and of penalty strength, and a model of the pool is the result of one of them.

```quote
We study 3 representative optimizers Momentum SGD, Adam, and RMSProp with different initial learning rates in our experiments to thoroughly evaluate this phenomenon.
```

## Remarks

- The learning rates and penalty grids differ by optimizer: momentum $0.9$ with initial learning rate in $\{0.1, 0.032, 0.01\}$ for momentum SGD, $\{0.001, 3.2 \cdot 10^{-4}, 10^{-4}\}$ for Adam, and $\{0.001, 3.2 \cdot 10^{-4}, 10^{-4}\}$ for RMSProp, with the penalty strength in $\{0, 10^{-4}, 5 \cdot 10^{-4}\}$ for the first two and $\{0, 10^{-4}, 3 \cdot 10^{-4}\}$ for RMSProp (Appendix A.3).
- The optimizer is one hyperparameter type of seven in the study, with three values each. A statement that names this condition is about the pool of models trained by any of the three, not about one of them.
- [[Adam]] and [[Stochastic gradient descent with momentum]] define two of the three optimizers; the wiki has no note for RMSProp, so the three are named here together rather than as three conditions.
- All three use a learning-rate decay by a factor of $0.1$ at the iterations $[60000, 90000]$ (Appendix A.3).