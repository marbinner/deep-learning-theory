---
type: definition
kind: procedure
summary: The parameter that maximizes the likelihood weighted by the luckiness function, a penalized maximum likelihood estimator and the maximum a posteriori estimator when the luckiness function is a probability density.
axis: algorithm
source: "[[grunwald2019minimum]]"
locator: "Section 2, Eq. (5)"
uses: ["[[Stochastic complexity]]"]
review: draft
---

The **MDL estimator** of a statistical model $\mathcal{M} = \{q_\theta : \theta \in \Lambda\}$ with luckiness function $v$ is

$$\hat\theta_v := \arg\max_{\theta \in \Lambda} \bigl( q_\theta(z^n) \, v(\theta) \bigr) = \arg\min_{\theta \in \Lambda} \bigl( -\log q_\theta(z^n) - \log v(\theta) \bigr) ,$$

the parameter that minimizes the code length of the data plus the code length of the parameter. It is a penalized maximum likelihood estimator, and it is the maximum a posteriori estimator when the luckiness function is a probability density; the source calls estimation this way the proper or in-model way of using the principle, in contrast with prediction from a universal distribution.

```quote
Note that $v$ is not necessarily a probability density — it does not have to be integrable. For any luckiness function $v$, we define the MDL estimator based on $v$ as

$$\hat{\theta}_{v}:=\arg\max_{\theta\in\Theta}p_{\theta}(z^{n})v(\theta)=\arg\min_{\theta\in\Theta}\ \{\ -\log p_{\theta}-[-\log v(\theta)]\ \}$$

(5)

The $v$-MDL estimator is a penalized ML estimator, which coincides with the Bayes MAP estimator based on prior $v$ whenever $v$ is a probability density.
```

> [!notation]
> - $\hat\theta_v$ — the MDL estimator with luckiness function $v$.

## Remarks

- The estimator is a procedure of the algorithm: it is what a setup does with the data, and it fixes no loss of its own beyond the negative log-likelihood.
- The luckiness function need not be integrable, so the estimator is more general than a maximum a posteriori estimator; the source notes that in practice a smooth $v$ makes the estimator almost indistinguishable from the maximum likelihood estimate when the number of parameters is small relative to the sample size.
- The source reports that this form covers penalized estimators beyond the ones with a code length interpretation, including the Lasso, for which the luckiness function is exponential in the sum of the absolute values of the coefficients.
