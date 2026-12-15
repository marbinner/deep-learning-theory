---
type: assumption
summary: The model is trained on the original MNIST training set and tested on test inputs corrupted by additive Gaussian noise whose scale varies.
axis: data
source: "[[izmailov2021what]]"
locator: "Appendix F"
review: draft
---

Models are trained on the original MNIST training set and evaluated on the MNIST test set with independent Gaussian noise of varying scale added to each input.

```quote
For all methods, we train the models on the original MNIST training set, and evaluate on the test set with random Gaussian noise $\mathcal{N}(0,\sigma^{2}I)$ of varying
scale $\sigma$.
```

## Remarks

- The source evaluates both the posterior predictive ensemble and individual posterior samples under this corruption.
- The experiment uses a fully connected network with two hidden layers of width 256, Hamiltonian Monte Carlo at temperatures one and 0.001, and stochastic gradient descent (Appendix F).
