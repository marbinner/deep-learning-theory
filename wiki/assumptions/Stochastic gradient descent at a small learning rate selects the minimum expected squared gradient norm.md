---
type: assumption
summary: Training is stochastic gradient descent at a finite learning rate, whose leading effect is the expected squared gradient norm; the minimizers considered are those of its small-learning-rate limit.
axis: algorithm
source: "[[ziyin2025proof]]"
locator: "Equations 12 and 13"
review: draft
---

Training is [[Stochastic gradient descent (definition)|stochastic gradient descent]] at a finite learning rate $\eta$ and batch size, which is equivalent to minimizing the loss plus $\eta$ times the expected squared gradient norm, the "entropy" of the source. The minimizers considered are those of the small-learning-rate limit: the global minima of the loss with the smallest expected squared gradient norm.

```quote
Recent works showed that training with SGD at a finite learning rate $\eta$ and batch size is equivalent to minimizing the following objective [...] which states that SGD training implicitly introduces an additional regularization term equal to the expected norm of the gradient. [...] We will consider the minimizers of the $\eta\to 0^{+}$ limit of the loss function, which is equivalent to finding the solution of [...] meaning that we are finding the minimal gradient norm solution $\theta$ with the constraint that $\theta$ is a global minimum of $L(\theta)$.
```

## Remarks

- The condition is about what the optimizer selects, not about the loss: among the global minima of a loss with a symmetry, it picks the one of smallest expected squared gradient norm. A result under this condition is a statement about the algorithm's selection, not about every minimizer.
- The equivalence between SGD at a finite learning rate and the loss plus the expected squared gradient norm is the classical backward-error analysis of the discretization; the source cites Barrett and Dherin (2020), Smith et al. (2021) and Ziyin et al. (2025) for it.
- The condition fails when the algorithm is changed: weight decay, gradient flow, label transformations, convergence to a saddle or local minimum, data heterogeneity beyond the shared view, and the edge of stability each break the alignment the condition supports ([[ziyin2025proof]], Section 5).