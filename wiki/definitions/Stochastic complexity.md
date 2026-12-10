---
type: definition
kind: quantity
summary: The logarithm of the integral, over all samples, of the largest likelihood that a model assigns to the sample, the smallest worst-case regret of a universal distribution for the model.
source: "[[grunwald2019minimum]]"
locator: "Section 2, Eq. (4)"
uses: ["[[Universal distribution]]"]
review: draft
---

The **stochastic complexity** of a statistical model $\mathcal{M} = \{q_\theta : \theta \in \Lambda\}$ with luckiness function $v$ at sample size $n$ is

$$\operatorname{comp}(\mathcal{M}; v) := \log \int_{\mathcal{Z}^n} \max_{\theta \in \Lambda} \bigl( q_\theta(z^n) \, v(\theta) \bigr) \, \mathrm{d}z^n ,$$

with the integral replaced by a sum when the data are discrete and the maximum by a supremum when it is not attained. With $v \equiv 1$ it is the logarithm of the integral of the largest likelihood over all samples, and the source calls it the model complexity: it is the smallest excess of the code length over the negative log-likelihood that a universal distribution for $\mathcal{M}$ can guarantee in the worst case, which is the result on the smallest worst-case regret, and it is defined when the integral is finite.

```quote
The logarithm of this integral is called the model complexity and is thus given by

$$\text{\sc comp}({\cal M};v):=\log\int\max_{\theta\in\Theta}(p_{\theta}(z^{n})v(\theta))dz^{n}\overset{\text{(if $v$ constant)}}{=}\log{\int p_{{\hat{\theta}_{\text{\sc ml}}}(z^{n})}(z^{n})dz^{n}}.$$

(4)

Here the integral is replaced by a sum
for discrete data, and $\max$ is replaced by $\sup$ if necessary.
```

> [!notation]
> - $\operatorname{comp}(\mathcal{M}; v)$ — the stochastic complexity of the model $\mathcal{M}$ with luckiness function $v$.
> - $v$ — the luckiness function: a nonnegative weight on the parameters, which need not integrate to one.
## Remarks

- The source's formula writes the maximum over the parameters of the model as a function of the sample, and its second form with $v \equiv 1$ replaces that maximum by the likelihood at the maximum likelihood estimate. Both are the same integral.
- The stochastic complexity is not the code length of any one sample: it is the amount by which the code length of the normalized maximum likelihood distribution exceeds the negative log-likelihood of the sample. For a regular model that amount is half the number of parameters times the logarithm of the sample size plus a constant, up to a term that vanishes, which is the MDL or BIC expansion of the result on the code length of a regular model.
- The value depends on the luckiness function, and the source treats the choice of $v$ as a modelling decision rather than as a property of the model: a probability density for $v$ makes the MDL estimator the maximum a posteriori estimator, and a constant $v$ gives the normalized maximum likelihood distribution. The Bayesian mixture is a separate universal distribution, with a prior $w$ of its own.
