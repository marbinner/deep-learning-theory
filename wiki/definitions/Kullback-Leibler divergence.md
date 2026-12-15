---
type: definition
kind: quantity
summary: The expected logarithmic ratio of two distributions on a finite set, the information-theoretic measure of how much one distribution differs from another.
aliases: [KL divergence]
source: "[[chodrow2017divergence]]"
locator: "Definition 2"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

For two probability distributions $\mu$ and $\nu$ on a finite set $\mathcal{A}$, the **Kullback–Leibler divergence** of $\nu$ from $\mu$ is

$$\operatorname{KL}(\mu \Vert \nu) = \sum_{a \in \mathcal{A}} \mu(a) \log \frac{\mu(a)}{\nu(a)} ,$$

with the conventions that a term with $\mu(a) = 0$ contributes nothing, that a term with $\mu(a) > 0$ and $\nu(a) = 0$ is infinite, and that the divergence is therefore infinite when $\nu$ gives zero probability to a value that $\mu$ gives positive probability.

```quote
#### Definition 2 (Kullback-Leibler Divergence) . For $p,q\in\mathcal{P}^{X}$, the Kullback-Leibler (KL) divergence of $q$ from $p$ is $$d(p,q)\triangleq\sum_{x\in\mathcal{X}}p(x)\log\frac{p(x)}{q(x)}\;,$$ where we are using the conventions that $\log\infty=\infty$, $\log 0=-\infty$, $0/0=0$, and $0\times\infty=0$.
```

> [!notation]
> - $\mu$, $\nu$ — probability distributions on a finite set.
> - $\mathcal{A}$ — the finite set on which the distributions are defined.
> - $a$ — a value in $\mathcal{A}$.

## Remarks

- The source writes the two distributions `p` and `q` and the divergence `d(p,q)`; here they are $\mu$ and $\nu$ and $\operatorname{KL}(\mu \Vert \nu)$, because $p$ is the number of parameters throughout the wiki.
- The divergence is measured in nats, since the logarithm is natural. It is not symmetric and does not satisfy the triangle inequality, so it is a divergence and not a distance.
- It is the quantity that [[Gibbs' inequality]] bounds below, and the quantity through which [[Mutual information]] is defined.
