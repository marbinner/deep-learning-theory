---
type: assumption
summary: "The number of production rules per symbol is much larger than one and much smaller than the number of possible input tuples."
axis: regime
source: "[[cagnetta2025learning]]"
locator: "Section 5.1, before Eq. (18)"
review: draft
---

In a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]] with branching factor $s$ and vocabulary size $v$, the number $q$ of production rules per symbol satisfies

$$1 \ll q \ll v^{s-1},$$

so that each symbol has many rules while all $v$ symbols together generate only a fraction $q/v^{s-1}$ of the $v^{s}$ possible $s$-tuples of input tokens.

```quote
In the limit where $1\,{\ll}\,m\,{\ll}\,v^{s-1}$, $\left\langle|\mathcal{V}_{c,\ell}|\right\rangle$ approaches $1$ as $\ell$ grows. In this limit, and for large $\ell$, we can neglect the cases where $|\mathcal{V}_{c,\ell}|\,{>}\,2$.
```

## Remarks

- The source writes `m` for the number of rules per symbol; this note writes $q$.
- The condition is used in Section 5.1 to evaluate the average cross-entropy of the $s^\ell$-gram approximations and to show that its approach to the residual cross-entropy depends on the level in the same way as in the uniform model.
- The condition is stronger than the unambiguity requirement $q \le v^{s-1}$ of the random hierarchy model: it requires $q$ to be large relative to one and strictly smaller than $v^{s-1}$ in the limit.
