---
type: assumption
summary: "Permutation pointer chasing is considered on inputs with at least four times as many tokens as hops, M >= 4k."
axis: regime
source: "[[wang2026cache]]"
locator: "Proposition 4.4"
review: draft
---

In [[Permutation pointer chasing]], the number of tokens $M$ is at least four times the number of hops $k$: $M\geq 4k$. The source states the condition in Proposition 4.4 and in Conjecture 3.1; Theorem 3.2 is stated for any $M,k,s$ with $1\leq s\leq M$, and Theorems 3.8–3.9 only require $M\geq T+1$.

```quote
Any $(L,H,m,p,s)$-Cache-Transformer solving $\mathrm{PC}_{n,k}$ correctly on all inputs with $n\geq 4k$ satisfies $$L\;\geq\;\max\!\left(\left\lceil\frac{k-1}{s}\right\rceil,\;\left\lceil\frac{\log_{2}n}{Hmp}\right\rceil\right)\;\geq\;\max\!\left(\lceil k/s\rceil-1,\;\left\lceil\frac{\log_{2}n}{Hmp}\right\rceil\right).$$
```

> [!notation]
> - $M$ — the number of tokens of [[Permutation pointer chasing]]; the source writes it `n`.
> - $s$ — the maximum number of token positions in the shared cache at each layer; the source writes it `s`.
> - $T$ — the number of stages in the random-cache analysis of Section 3.3.

## Remarks

- The condition is on the regime part of the setup: it compares the number of tokens with the number of hops and excludes the dense regime $M=O(k)$, where Remark 4.20 notes that Proposition 4.4's unconditional max-bound still applies.
- The condition is weaker than the conjunction in [[Cache size at most a quarter of the square root of the domain]], which also assumes $M\geq M_0$ and $s\leq\sqrt{M}/4$.
