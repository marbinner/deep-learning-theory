---
type: definition
kind: quantity
summary: The expected negative logarithm of the probability of a random variable, the number of nats needed on average to describe one draw.
source: "[[chodrow2017divergence]]"
locator: "Definition 3"
uses: ["[[Kullback-Leibler divergence]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

For a random variable $U$ with distribution $\mu$ on a finite set $\mathcal{A}$, the **entropy** is

$$\mathrm{H}(U) = -\sum_{a \in \mathcal{A}} \mu(a) \log \mu(a) ,$$

measured in nats. It is also written $\mathrm{H}(\mu)$, for the distribution rather than the variable.

```quote
#### Definition 3 (Shannon Entropy) . The Shannon entropy of $p\in\mathcal{P}^{X}$ is $$H(p)\triangleq-\sum_{x\in\mathcal{X}}p(x)\log p(x)\;.$$ When convenient, we will also use the notation $H(X)$ to refer to the entropy of a random variable $X$ distributed according to $p$.
```

> [!notation]
> - $U$ — a random variable with values in a finite set.
> - $\mathrm{H}$ — the entropy of a random variable or of its distribution.

## Remarks

- The source writes the distribution `p` and the entropy `H(p)`, and also `H(X)` for a random variable `X`; here the variable is $U$ and its distribution is $\mu$, because $X$ is the design matrix and $p$ the number of parameters throughout the wiki. The entropy is written upright, $\mathrm{H}$, because the italic $H$ is the Hessian of the training objective.
- The entropy is the expected value of $-\log \mu(U)$, which the source calls the log-loss; its largest value on an alphabet of size $|\mathcal{A}|$ is $\log |\mathcal{A}|$, attained by the uniform distribution ([[Entropy is at most the logarithm of the alphabet size]]).
- The source relates the entropy to the divergence of the uniform distribution from the distribution in its Theorem 3: the entropy is the logarithm of the alphabet size less that divergence.
