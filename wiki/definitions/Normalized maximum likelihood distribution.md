---
type: definition
kind: object
summary: The distribution on samples whose probability is the largest likelihood of the model, normalized by its integral over all samples, so that it is the universal distribution with the smallest worst-case regret.
source: "[[grunwald2019minimum]]"
locator: "Section 2, Eq. (3)"
uses: ["[[Universal distribution]]", "[[Stochastic complexity]]"]
review: draft
---

The **normalized maximum likelihood distribution** of a statistical model $\mathcal{M} = \{q_\theta : \theta \in \Lambda\}$ with luckiness function $v$ is the distribution on samples

$$u^{\mathrm{nml}}(z^n) := \frac{\max_{\theta \in \Lambda} \bigl( q_\theta(z^n) \, v(\theta) \bigr)}{\displaystyle\int_{\mathcal{Z}^n} \max_{\theta \in \Lambda} \bigl( q_\theta(z^n) \, v(\theta) \bigr) \, \mathrm{d}z^n} ,$$

with the integral replaced by a sum for discrete data. It is the largest likelihood that the model assigns to the sample, divided by the integral of that largest likelihood over every sample, so that it is a distribution; the denominator is the exponential of the [[Stochastic complexity]]. With $v \equiv 1$ it is the distribution that Shtarkov introduced, and it is defined whenever the normalizing integral is finite.

```quote
In its general form, the NML distribution and ‘MDL estimators’ depend on a function $v:\Theta\rightarrow\mathbb{R}^{+}_{0}$. The definition is then given by

$${p}^{\text{\sc nml}}_{{v}}(z^{n}):=\frac{\max_{\theta\in\Theta}p_{\theta}(z^{n})v(\theta)}{\int\max_{\theta\in\Theta}p_{\theta}(z^{n})v(\theta)dz^{n}}\overset{\text{(if $v$ constant)}}{=}\frac{p_{{\hat{\theta}_{\text{\sc ml}}}(z^{n})}(z^{n})}{\int p_{{\hat{\theta}_{\text{\sc ml}}}(z^{n})}(z^{n})dz^{n}},$$

(3)

which is defined whenever the normalizing integral is finite.
```

## Remarks

- The name is the source's: normalized maximum likelihood, or NML. The source notes that the modern version with a nonuniform luckiness function might better be called normalized penalized maximum likelihood.
- The distribution is not in the model: it is a single distribution on samples, and the source calls estimation with it improper for that reason.
- The definition is the one the result on the smallest worst-case regret is about, and the stochastic complexity is the logarithm of its normalizing constant.
