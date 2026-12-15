---
type: result
summary: The entropy of a random variable on a finite set is at most the logarithm of the number of values it can take, with equality exactly for the uniform distribution.
rigor: proved
kind: theorem
provenance: published
source: "[[chodrow2017divergence]]"
locator: "Theorem 3 and the remark after it"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Entropy of a random variable]]"]
uses: ["[[Entropy of a random variable]]", "[[Gibbs' inequality]]"]
about: ["[[Information theory basics]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $U$ be a random variable with distribution $\mu$ on a finite set $\mathcal{A}$ of size $|\mathcal{A}|$. Then

$$\mathrm{H}(U) \le \log |\mathcal{A}| ,$$

with equality if and only if $\mu$ is the uniform distribution on $\mathcal{A}$.

```quote
#### Remark . In words, $d(p,u)$ is your surprise if you thought the suit distribution was uniform and then found it was in fact $p$. If you are relatively unsurprised, then $p$ is very close to uniform. Indeed, Gibbs’ inequality (Theorem 2) immediately implies that $H(p)$ assumes its largest value of $\log m$ exactly when $p=u$.
```

## Proof

In the source. The entropy is $\log |\mathcal{A}|$ less the divergence of the uniform distribution from $\mu$ (its Theorem 3), and [[Gibbs' inequality]] says that this divergence is nonnegative and zero only when $\mu$ is uniform.

## Remarks

- The source writes the alphabet size `m`; here it is $|\mathcal{A}|$, because $m$ is the width throughout the wiki.
- The bound is what makes the entropy of a choice among $|\mathcal{A}|$ equally likely values equal to $\log |\mathcal{A}|$.
- The source's first remark after the theorem computes the entropy of a uniform suit as $\log 4 = 2 \log 2$; the second, quoted above, states the general bound.
