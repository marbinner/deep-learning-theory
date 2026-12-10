---
type: assumption
summary: The parameters are a local maximizer of the log posterior, the sum of the log likelihood of the training labels and the log prior.
axis: algorithm
source: "[[daxberger2021laplace]]"
locator: "Section 2, Equations (1) to (3)"
review: draft
---

The training set is a collection of $n$ independent examples $(x_i, y_i)$. The fitted parameters $\hat\theta$ are a local maximizer of the log posterior, which the source writes as the sum of a log likelihood and a log prior,

$$\hat\theta = \arg\max_\theta \sum_{i=1}^{n} \log \mathbb{P}(y_i \mid f(x_i; \theta)) + \log \mathbb{P}(\theta),$$

so that with $\mathcal{L} = -\sum_i \log \mathbb{P}(y_i \mid f(x_i; \theta)) - \log \mathbb{P}(\theta)$ the parameters minimize $\mathcal{L}$: a regularized empirical risk, whose penalty is the negative log prior. With weight decay $\tfrac{1}{2}\varrho^{-2}\lVert\theta\rVert^2$ the prior is centred Gaussian, $\mathbb{P}(\theta) = \mathcal{N}(\theta; 0, \varrho^2 I)$, and with a squared loss the likelihood is Gaussian.

```quote
From the Bayesian viewpoint, these terms can be identified with i.i.d. log- likelihoods and a log-prior, respectively and, thus, $\theta_{\text{MAP}}$ is indeed a maximum a-posteriori (MAP) estimate: [...] Hence, the exponential of the negative training loss $\exp(-\mathcal{L}(\mathcal{D};\theta))$ amounts to an unnormalized posterior.
```

> [!notation]
> - $\varrho$ — the standard deviation of a centred Gaussian prior on the parameters.

## Remarks

- The maximum need not be unique, and the statement below fixes which one it means by expanding around the one that the training produced. Nothing is assumed about how it was found.
- This is stronger than an [[exact minimizer of the training objective]] only in that the objective is a negative log posterior rather than any training loss; the two agree when the loss and the penalty are the log likelihood and the log prior of the same model.
- [[daxberger2021laplace]] note that the approximation is then built post hoc, on a network already trained, so the parameters may come from any optimizer.