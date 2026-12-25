---
type: paper
title: "Exponentiated Gradient Algorithms for Conditional Random Fields and Max-Margin Markov Networks"
authors: [Michael Collins, Amir Globerson, Terry Koo, Xavier Carreras, Peter L. Bartlett]
year: 2008
venue: "Journal of Machine Learning Research 9:1775-1822"
url: "https://www.jmlr.org/papers/v9/collins08a.html"
summary: "Trains log-linear and max-margin models with a squared penalty by multiplicative updates of the convex dual, and proves rates of convergence for a batch and an online version."
review: draft
---

## What it shows

- **Section 2.2, the dual of a log-linear model**: the sum of the losses $-\log p(y_i\mid x_i)$ plus $\frac{\lambda}{2}\lVert w\rVert^2$ has a convex dual, which the authors credit to Lebanon and Lafferty (2002). It minimizes the sum of the negative entropies of one distribution over the labels per example, plus $\frac1{2\lambda}$ times the squared norm of a weighted sum of feature differences. Its least value is minus the least value of the primal problem.
- **Section 2.3** has the corresponding dual for the max-margin loss, which the authors credit to Taskar et al. (2004).
- **Theorem 1**: for a small enough learning rate, the batch algorithm approaches the best dual value at least as fast as one over the number of iterations, and exponentially fast for log-linear models.
- **Theorem 2**: the same for the mean of the algorithm that updates the dual variables of one random example at a time, with a factor of the number of examples in the rates.

## Limits

- The models are linear in fixed features. Features that are trained as well are not treated.
- Theorem 2 is about the mean over the random order of the examples. The paper gets a statement with high probability by repeating the run (Section 5.1).

The strength of the penalty is $\lambda$ here and `C` in the paper.
