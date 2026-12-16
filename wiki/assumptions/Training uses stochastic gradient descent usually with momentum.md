---
type: assumption
summary: The networks are trained by stochastic gradient descent, usually with additional features such as momentum.
axis: algorithm
source: "[[goodfellow2014qualitatively]]"
locator: "Section 2"
review: draft
---

Training minimizes the training objective by stochastic gradient descent, usually with additional features such as momentum, from a small random initialization until convergence or an early-stopping criterion.

```quote
We then train using
stochastic gradient descent (usually with extra features such as momentum)
to minimize $J({\bm{\theta}})$ until
reaching convergence (usually some early stopping criterion).
```

## Remarks

- This is the training algorithm reported in Section 2 of [[goodfellow2014qualitatively]]. The paper says the maxout network on MNIST with adversarial training was trained with SGD with momentum (Section 3), and Appendix A lists the configurations for each model; it does not give every optimizer hyperparameter.
