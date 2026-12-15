---
type: assumption
summary: "Pointer chasing is considered with at least 4k tokens, with M at least a threshold M0, and with a cache of at most sqrt(M)/4 tokens per layer."
axis: regime
source: "[[wang2026cache]]"
locator: "Conjecture 3.1"
review: draft
---

In the pointer-chasing problem of [[Permutation pointer chasing]], the number of tokens $M$ is at least a universal threshold $M_0$ and at least four times the number of hops, and the cache size $s$ is at most $\sqrt{M}/4$: $M\geq M_0$, $M\geq 4k$ and $s\leq\sqrt{M}/4$. The source states these inequalities in Conjecture 3.1 as the regime in which the product depth lower bound is conjectured, and says the restriction $s\leq\sqrt{M}/4$ is needed for the cycle-structure argument of Lemmas 4.16 and 4.17; outside it only the unconditional max-bound of Proposition 4.4 is conjectured.

```quote
There exist universal constants $c>0$ and $n_{0}\geq 1$ such that for all $n\geq n_{0}$, any $(L,H,m,p,s)$-Cache-Transformer with a locality-respecting cache controller (Definition 4.6) solving $\mathrm{PC}_{n,k}$ correctly on all inputs with $n\geq 4k$ and $s\leq\sqrt{n}/4$ satisfies [...]
```

> [!notation]
> - $M$ — the number of tokens of the input; the source writes it `n`.
> - $M_0$ — the universal threshold on $M$; the source writes it `n_0`.
> - $s$ — the maximum number of cached tokens per layer.

## Remarks

- The first two inequalities, $M\geq M_0$ and $M\geq 4k$, are the asymptotic and non-sparse conditions of Conjecture 3.1; the cache inequality $s\leq\sqrt{M}/4$ is the regime in which the source's proof strategy for the product conjecture applies.
- This condition is on the regime part of the setup only. It is assumed by [[The depth of pointer chasing is the product of cache reachability and bandwidth]] and by the source's corollaries that rely on that conjecture; the unconditional bound of Theorem 3.2 does not need this condition, and Proposition 4.4 needs only the conjunct $M\geq 4k$, not the cache bound $s\leq\sqrt{M}/4$.
