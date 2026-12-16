---
type: result
summary: "Pass@k is the Beta-weighted integral of Cover@tau against k(1-tau)^(k-1), and as k grows its limit is the fraction of tasks with nonzero per-trial success probability."
rigor: proved
kind: proposition
provenance: published
source: "[[dragoi2025beyond]]"
locator: "Section 5, Proposition 1, Corollary 1 and Remark 2"
assumes: ["[[Pass-fail problems]]", "[[Repeated sampling from a language model]]"]
uses: ["[[Coverage at a reliability threshold]]", "[[Coverage of repeated sampling]]"]
independent-of: [data, architecture, initialization, objective, regime]
quantity: ["[[Coverage of repeated sampling]]", "[[Coverage at a reliability threshold]]"]
about: ["[[Discovery versus reweighting of solutions]]"]
review: draft
---

For tasks scored as right or wrong ([[Pass-fail problems]]) and sampled independently by [[repeated sampling from a language model]], let $s_i$ be the per-trial success probability of task $i$ and let $G(\tau)$ be its [[Coverage at a reliability threshold]] curve. For every $k\geq 1$, the [[coverage of repeated sampling|Pass@k]] is

$$\operatorname{Pass@}k=\int_0^1 k(1-\tau)^{k-1}G(\tau)\,\mathrm{d}\tau=\mathbb{E}_{\tau\sim\operatorname{Beta}(1,k)}[G(\tau)].$$

As $k\to\infty$, the weight concentrates at $\tau=0$, so $\operatorname{Pass@}k\to G(0^+)$, the fraction of tasks with nonzero per-trial success probability; if every task has $s_i>0$, the limit is $1$.

```quote
For any $k\geq 1$,
$$\mathrm{\text{Pass@}k}=\int_{0}^{1}k(1-\tau)^{k-1}\,G(\tau)\,d\tau,$$
where $G(\tau)$ denotes the Cover@$\tau$ curve. [...] As $k\to\infty$, the weighting distribution $\mathrm{Beta}(1,k)$ concentrates at $\tau=0$. Therefore $$\lim_{k\to\infty}\text{Pass@}k=G(0^{+}),$$ the fraction of tasks with nonzero success probability. If every $p_{i}>0$, then $\text{Pass@}k\to 1$.
```

## Proof

In the source, Proposition 1 evaluates the integral of the density of $1-(1-s)^k$ term by term; Corollary 1 identifies the Beta(1, $k$) weight, and Remark 2 takes the limit (Section 5).

## Remarks

- The source writes the number of tasks as `T` and the per-trial success probabilities as `p_i`; this note uses $s_i$ from [[Coverage at a reliability threshold]].
- The source notes that a weighted average of reliability thresholds favors low thresholds as $k$ grows; it proposes Cover@tau to make the reliability threshold explicit (Sections 4 and 5).
- The source's later Proposition 2 shows that dominance in Cover@tau at every threshold implies dominance in Pass@k for every $k$, while the converse can fail (Section 5).
