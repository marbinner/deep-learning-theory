---
type: assumption
summary: The training objective adds an l2 penalty on the parameters with coefficient 10^-5.
axis: objective
source: "[[martens2015optimizing]]"
locator: "Section 13"
review: draft
---

Training adds an $\ell_2$ penalty on the parameters with coefficient $\lambda = 10^{-5}$ to the objective: the term added is $\frac{\lambda}{2}\lVert\theta\rVert_2^2$.

```quote
We included $\ell_{2}$ regularization with a coefficient of $\eta=10^{-5}$ in each of these three optimization problems (i.e. so that $\frac{\eta}{2}\|\theta\|_{2}^{2}$ was added to the objective), which is lower than what was used by Martens (2010), but higher than what was used by Sutskever et al. (2013).
```

## Remarks

- The source writes the coefficient as `\eta`; the wiki writes $\lambda$, because $\eta$ is the learning rate.
- The source applies the penalty to each of the three autoencoder problems, and it compares the coefficient with the values used in the work it cites.
- The penalty is on all the parameters of the network, not on a subset of them.