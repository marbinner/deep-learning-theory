---
type: result
summary: The expected supremum of a normalized sub-Gaussian process on a totally bounded set is at most a constant times the integral over scales of the square root of the logarithm of the covering number.
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2026empirical]]"
locator: "Theorem 3.8"
uses: ["[[Covering number of a set]]", "[[Metric entropy of a set]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Covering numbers and metric entropy]]"]
review: draft
---

Let $(A, \rho)$ be a pseudo-metric space and let $\mathcal{K} \subseteq A$ be a totally bounded set whose diameter is at most $D > 0$. Let $(Z_t)_{t \in \mathcal{K}}$ be a normalized sub-Gaussian process with parameter $c > 0$: there is $t_0 \in \mathcal{K}$ with $Z_{t_0} = 0$, and for all $t, t' \in \mathcal{K}$ and $u \in \mathbb{R}$,

$$\log \mathbb{E}\exp\left( u (Z_t - Z_{t'}) \right) \le \frac{u^2 c^2 \rho(t, t')^2}{2} .$$

Suppose that each $Z_t$ is measurable, that the exponential moments of its increments are integrable, that its sample paths are continuous on $\mathcal{K}$, and that its entropy integral is finite. Then

$$\mathbb{E} \sup_{t \in \mathcal{K}} Z_t \le 12\sqrt{2}\, c \int_0^D \sqrt{\log N(\mathcal{K}, \rho, \varepsilon)} \, \mathrm{d}\varepsilon ,$$

where $N(\mathcal{K}, \rho, \varepsilon)$ is the [[Covering number of a set|covering number]] of $\mathcal{K}$ at radius $\varepsilon$.

```quote
Theorem 3.8 ( Dudley's Entropy Integral Bound ) . Let $(A,d)$ be a pseudo-metric space and $s\subseteq A$ a totally bounded set with diameter at most $D>0$. Let $\{X_{t}\}_{t\in s}$ be a normalized sub-Gaussian process with parameter $\sigma>0$, which has integrable exponential-moment for increments and continuous sample paths on $s$, assume that the entropy integral is finite. Then, $$\mathbb{E}\left[\sup_{t\in s}X_{t}\right]\leq 12\sqrt{2}\sigma\cdot\int_{0}^{D}\sqrt{\log N(\varepsilon,s,d)}\,d\varepsilon\,,$$ where $N(\varepsilon,s)$ denotes the $\varepsilon$-covering number of $s$.
```

> [!notation]
> - $D$ — a bound on the diameter of the set $\mathcal{K}$.
> - $Z_t$ — the random process: a real-valued random variable for each index $t \in \mathcal{K}$.
> - $c$ — the sub-Gaussian parameter of the process.
> - $u$ — the argument of the moment generating function of an increment.
> - $t_0$ — a point of $\mathcal{K}$ at which the process is zero.

## Proof

In the source, Theorem 3.8 is proved by chaining in Section 3.2 and Appendix B. The proof constructs dyadic nets of $\mathcal{K}$ at scales $D/2^k$, writes the increment of the process along the chain that joins a point to its successive approximations as a telescoping sum, bounds each level by a finite maximum of sub-Gaussian variables, and sums the levels. Two limit arguments then pass from finite nets to a countable dense set, by Fatou's lemma, and from that set to the whole of $\mathcal{K}$, by path continuity.

## Remarks

- The source writes `A`, `d`, `s`, `X_t` and `σ` for the space, the distance, the set, the process and the sub-Gaussian parameter. This wiki uses $\rho$ for the distance, $\mathcal{K}$ for the set, $Z_t$ for the process and $c$ for the parameter, because $d$ is the input dimension and $\sigma$ is a standard deviation. The quote keeps the source's symbols. The source's natural-language statement leaves measurability implicit; its Lean statement requires each $Z_t$ to be measurable, and this note states that hypothesis.
- The inequality is in expectation. It bounds the expected supremum of the process, not the supremum itself, and it needs no Gaussian assumption: sub-Gaussian increments are enough.
- The constant $12\sqrt{2}$ is the source's. It is not claimed to be the smallest possible, and the bound is a rate in the metric entropy rather than a numerical guarantee.
- The metric entropy enters through its square root, and the integral runs over all scales up to the diameter. A set whose covering number grows polynomially in the reciprocal of the scale therefore has a finite entropy integral, while a set whose covering number grows exponentially in a dimension pays the square root of that dimension, as the Euclidean ball does ([[The covering number of the Euclidean ball is at most exponential in the dimension]]).
