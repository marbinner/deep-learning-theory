---
type: assumption
summary: "The models are trained by stochastic gradient descent, with a fixed learning rate on synthetic data and a decaying one with momentum on MNIST-CIFAR."
axis: algorithm
source: "[[shah2020pitfalls]]"
locator: "Appendix B"
review: draft
---

On the synthetic datasets training uses stochastic gradient descent with fixed learning rate $0.1$, batch size $256$ and $\ell_2$ regularization $5\cdot 10^{-7}$. On MNIST-CIFAR it uses SGD with initial learning rate $0.05$, decay factor $0.2$ every $30$ epochs, momentum $0.9$ and $\ell_2$ regularization $5\cdot 10^{-5}$, with no data augmentation and at most $500$ epochs, stopping early when the training loss falls below $10^{-2}$.

```quote
On synthetic datasets, we use Stochastic Gradient Descent (SGD) with (fixed) learning rate $0.1$ and batch size $256$, and $\ell_{2}$ regularization $5\cdot 10^{-7}$. On MNIST-CIFAR datasets, we use SGD with initial learning rate $0.05$ with decay factor of $0.2$ every $30$ epochs, momentum $0.9$ and $\ell_{2}$ regularization $5\cdot 10^{-5}$. We do not use data augmentation. We run all models for at most 500 epochs and stop early if the training loss goes below $10^{-2}$.
```

## Remarks

The source does not name the loss function in this appendix; the empirical result therefore lists the objective as unreported.
