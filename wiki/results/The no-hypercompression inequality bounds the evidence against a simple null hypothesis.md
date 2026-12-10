---
type: result
summary: For a simple null hypothesis, the probability that any distribution compresses the data better than the null by a given number of nats is at most two to the minus that number.
rigor: proved
kind: theorem
provenance: published
source: "[[grunwald2019minimum]]"
locator: "Section 3.3, Eq. (27)"
assumes: ["[[Simple null hypothesis]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Universal distribution]]"]
review: draft
---

Let $q_0$ be a [[Simple null hypothesis]] on samples of length $n$, and let $u$ be any distribution on the same samples, with $D(z^n) = -\log u(z^n) + \log q_0(z^n)$ the excess of the code length of the alternative over that of the null on the sample $z^n$. Then for every $K > 0$,

$$\mathbb{P}_0\bigl( D(z^n) \le -K \bigr) \ \le \ 2^{-K} ,$$

where the probability is over the sample drawn from $q_0$. No matter which distribution $u$ is used, the probability that it compresses the data better than the null by $K$ nats or more is exponentially small in $K$ when the null is true, and the bound does not depend on the sample size.

```quote
This additional motivation is given by the no hyper-compression inequality (G07), a mathematical result stating that, no matter how $\bar{p}_{1}$ is defined, as long as it is a probability distribution, we have for all $K>0$, and $0\leq\alpha\leq 1$

$$P_{0}(D(Z^{n})\leq-K)\leq 2^{-K},\text{\ i.e.\ }P_{0}\left(\frac{p_{0}(Z^{n})}{\bar{p}_{1}(Z^{n})}\leq\alpha\right)\leq\alpha.$$

(27)

This expresses, in terms of sequential log-loss prediction (compression), that, if $P_{0}$ is true, then the probability that one can predict data better, by $K$ or more loss units, by predictions based on $\bar{p}_{1}$ rather than $p_{0}$, is exponentially small in $K$ — and this holds independently of the sequence length $n$.
```

> [!notation]
> - $D(z^n)$ — the code length of the sample under the alternative minus that under the null.

## Proof

The source states the inequality in Section 3.3 as a mathematical result, the no-hypercompression inequality, and attributes it to Grünwald (2007). It follows because on the event $q_0(z^n) / u(z^n) \le 2^{-K}$ the null assigns the sample at most $2^{-K}$ times the probability that the alternative assigns it, so summing the probability of the null over that event gives at most $2^{-K}$.

## Remarks

- The source notes that the inequality is the reason MDL testing keeps the guarantee of a test of a fixed significance level, and that the inequality is usually strict, which is what lets the guarantee survive optional continuation: the code length differences of several tests can be added and still give a valid bound.
- The result holds for a simple null hypothesis. For a composite null, in which the null is a family of distributions, the source reports that the inequality usually holds only for some distribution in the family, and that a separate construction is needed.
- The inequality is about the null being true and says nothing about a learning algorithm: it holds for every alternative distribution and every sample size, so it names no condition on the regime.
