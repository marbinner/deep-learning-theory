---
type: result
summary: On the two-cluster Gaussian mixture, the Hebbian classifier with an optimally chosen bias attains the Bayes-optimal classification error in the high-dimensional limit.
rigor: proved
kind: proposition
provenance: published
source: "[[mignacco2020role]]"
locator: "Section II.2, Eqs. (12) and (20)"
models: ["[[Gaussian mixture classification]]"]
assumes: ["[[Gaussian mixture classification task]]", "[[Proportional asymptotics]]", "[[Hebbian classifier]]", "[[Linear predictor]]"]
independent-of: [initialization, objective]
quantity: ["[[Classification error]]"]
review: draft
---

Consider the two-cluster [[Gaussian mixture classification task]], with a fraction $\rho$ of the examples in the cluster labelled $+1$ and noise variance $\nu$, in the limit [[Proportional asymptotics|in which the input dimension and the number of samples grow together]] with $d/n\to\gamma$. The [[Hebbian classifier]] $\hat w$ of the training set has overlap $\frac{1}{d}\,(v^\star)^\top \hat w\to 1$ with the direction of the clusters and squared norm $\frac{1}{d}\lVert\hat w\rVert^2\to 1+\nu\gamma$. Add a bias $\mu$ to its output $\hat w^\top x/\sqrt{d}$ and set it to the value that minimizes the [[Classification error|classification error]],

$$\mu=\frac{\nu(1+\nu\gamma)}{2}\log\frac{\rho}{1-\rho}.$$

Then the classification error of the resulting classifier equals the Bayes-optimal error of [[The Bayes-optimal error of a two-cluster Gaussian mixture has a closed form|the best classifier of the task]].

> [!notation]
> - $\mu$ — the bias added to the output of the Hebbian classifier, at its optimal value.

```quote
It is straightforward to check that, for ${\bf\hat{w}}_{\rm Hebb}$, one has in large dimension $m=1$ and $q=(1+\tfrac{\Delta}{\alpha})$. If one further optimizes the bias (for instance by cross validation) and uses its optimal value $b=\tfrac{\Delta q}{2m}\log\tfrac{\rho}{1-\rho}$, plugging these in eq. (12) one reaches Bayes-optimal performance $\varepsilon_{\rm{gen}}^{\rm Hebb}=\varepsilon_{\rm{gen}}^{\rm BO}$.
```

## Proof

In the source, Section II.2. The overlap and the squared norm of the Hebbian weight vector are computed in the limit, and substituting them and the optimal bias into the asymptotic formula for the generalization error of Theorem 2 gives the Bayes-optimal error of Eq. (19). The source writes the ratio of samples to dimension as `\alpha` and the noise variance as `\Delta`; this note writes $\gamma$ for the reciprocal ratio $d/n$ and $\nu$ for the noise variance, so that `q` is $1+\nu\gamma$ and the optimal `b` is $\frac{\nu(1+\nu\gamma)}{2}\log\frac{\rho}{1-\rho}$.

## Remarks

- **What the estimator is.** It is one pass over the training set, with no optimization: the average of the labelled inputs. The only quantity beyond the one-pass weight vector is the bias, and its optimal value depends on the noise variance and the cluster sizes.
- **What it does not say.** The classifier is linear, and the result is for the two-cluster task. Nothing is claimed for a network with hidden units, or for the error of the estimator on a finite sample.
- **The role of the bias.** The optimal bias vanishes when the clusters have equal size and is nonzero otherwise, which is how the classifier accounts for the prior. The source notes that the bias can be chosen by cross validation rather than from the model.
