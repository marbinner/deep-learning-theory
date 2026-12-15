---
type: result
summary: "Any per-window distinguishability counting argument applied to pointer chasing gives at most the cache-reachability bound ceil(k/s) when J m q is at least log2 M."
rigor: proved
kind: theorem
provenance: published
source: "[[wang2026cache]]"
locator: "Theorem 3.6"
assumes: ["[[Cache-restricted transformer]]", "[[Permutation pointer chasing]]"]
uses: ["[[Per-window distinguishability counting argument]]"]
independent-of: [initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Depth and precision in attention]]"]
review: draft
---

Let $\mathcal{A}$ be any [[Per-window distinguishability counting argument]] applied to [[Permutation pointer chasing]] $\mathrm{PC}^{\mathrm{perm}}_{M,k}$ with $M$ tokens, in the setting of a $J$-head, width-$m$, $q$-bit [[Cache-restricted transformer]] with cache size $s$. Then at each window $a$ the per-window output count $r_a$ satisfies $r_a\leq M$, so the per-window depth factor $\beta$ derived from $\mathcal{A}$ satisfies
$$\beta\leq\left\lceil\frac{\log_2 M}{J m q}\right\rceil.$$
In particular, when $J m q\geq\log_2 M$, $\beta\leq 1$, and $\mathcal{A}$ yields at most $L\geq\mathcal{W}=O(\lceil k/s\rceil)$, the cache-reachability bound. The same saturation holds for any modification of the task whose per-window output lies in a set of size at most $M$. The source writes the number of tokens `n`, the number of heads `H`, the width `m`, the precision `p` and the per-window count `M_j`; this note writes $M$, $J$, $m$, $q$ and $r_a$.

```quote
Theorem 3.6 (Bandwidth barrier) . Let $\mathcal{A}$ be any per-window distinguishability counting argument (Definition 3.5) applied to $\mathrm{PC}_{n,k}$. Then for each window $j$, the per-window output count $M_{j}$ satisfies $M_{j}\leq n$, so the bandwidth factor $B$ derived from $\mathcal{A}$ satisfies $B\leq\lceil\log_{2}n/(Hmp)\rceil$. In particular, when $Hmp\geq\log_{2}n$, $B\leq 1$, and $\mathcal{A}$ yields at most $L\geq W=O(\lceil k/s\rceil)$, matching the cache-reachability bound. Furthermore, the barrier is structural: any modification of $\mathrm{PC}_{n,k}$ that keeps per-window output within $[n]$ inherits $M_{j}\leq n$ and the same saturation.
```

> [!notation]
> - $J$, $q$, $s$ — the head count, number of precision bits and cache size of [[Cache-restricted transformer]]; the source writes the head count `H` and the precision `p`.
> - $M$ — the number of tokens of [[Permutation pointer chasing]]; the source writes it `n`.
> - $\mathcal{A}$ — an arbitrary per-window distinguishability counting argument.
> - $a$ — the index of a window of the chain; the source writes it `j`.
> - $r_a$ — a lower bound on the number of distinct per-window outputs the algorithm must distinguish at window $a$; the source writes it `M_j`.
> - $\beta$ — the per-window depth factor; the source writes it `B`.
> - $\mathcal{W}$ — the number of windows; the source writes it `W`.
> - $\tau_a$ — the chain index of the output at the end of window $a$.

## Proof

The source proves the theorem immediately after Definition 3.5. The per-window output of $\mathrm{PC}^{\mathrm{perm}}_{M,k}$ is $z_{\tau_a}=\gamma^{\tau_a}(1)$, which lies in $[M]$ and takes at most $M$ distinct values as the permutation $\gamma$ varies, whatever the conditioning on earlier query states. By definition $r_a$ is a lower bound on the support size of that output under a conditioning, so $r_a\leq M$; substituting into the per-window form gives $\beta\leq\lceil\log_2 M/(J m q)\rceil$, which equals $1$ when $J m q\geq\log_2 M$. Any modification whose per-window output remains in a set of size at most $M$ has the same bound.

## Remarks

- The theorem is a statement about the reach of a proof technique, not about the depth of a particular model. It does not say that no lower bound better than $\lceil k/s\rceil$ is true when $J m q\geq\log_2 M$, only that a per-window distinguishability counting argument cannot prove one. The source's Remark 3.7 compares this to a "natural proofs" barrier.
- The barrier identifies ways it could be bypassed: translating unconditional communication-complexity lower bounds for pointer chasing into depth lower bounds, counting joint cache states rather than the single query state, or studying multi-output tasks that force more than $\log M$ bits of output. The source lists these as Open Problem 3.
- In the opposite regime $J m q<\log_2 M$, the bandwidth factor is larger than one and the conjectured product bound is quantitatively stronger than cache reachability alone; the source's discussion says this is the regime of narrow or low-precision models.
