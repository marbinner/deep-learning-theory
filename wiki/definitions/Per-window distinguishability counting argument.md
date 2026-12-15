---
type: definition
kind: object
summary: "A lower-bound proof that decomposes depth as a number of windows times a per-window bound from counting distinct outputs to distinguish."
source: "[[wang2026cache]]"
locator: "Definition 3.5"
review: draft
---

For a [[Cache-restricted transformer]] with cache size $s$ and a [[Permutation pointer chasing]] task with $M$ tokens and $k$ hops, a lower-bound proof is a **per-window distinguishability counting argument** if it decomposes a depth bound as $L\geq\mathcal{W}\beta$, where $\mathcal{W}$ is a number of windows with $\mathcal{W}=\Omega(\lceil k/s\rceil)$ and $\beta$ is a per-window depth bound of the form
$$\beta\geq\left\lceil\frac{\log_2 r_a}{J m q}\right\rceil,$$
where $r_a$ is a lower bound, at window $a$, on the number of distinct per-window outputs $z_{\tau_a}$ that the algorithm must distinguish among inputs sharing a common pre-window query state $u_0^{(l_{a-1})}$. The class includes the proof strategy for the product conjecture and all reachability-plus-counting combinations. The source writes the per-window bound `B`, the output count `M_j`, the number of heads `H`, the width `m`, the precision `p` and the number of tokens `n`; this note writes them $\beta$, $r_a$, $J$, $m$, $q$ and $M$.

```quote
A lower-bound proof is a per-window distinguishability counting argument if it decomposes $L\geq W\cdot B$, where $W=\Omega(\lceil k/s\rceil)$ is a number of windows and $B$ is a per-window depth bound of the form $$B\;\geq\;\left\lceil\frac{\log_{2}M_{j}}{Hmp}\right\rceil,$$ where $M_{j}$ is a lower bound, at window $j$, on the number of distinct per-window outputs $z_{\tau_{j}}$ that the algorithm must distinguish among inputs sharing a common pre-window query-state $X^{(\ell_{j-1})}_{0}$. This class includes the proof strategy for Conjecture 3.1, all reachability-plus-counting combinations, and finite-precision adaptations of (Sanford et al., 2024)’s technique.
```

> [!notation]
> - $\mathcal{W}$ — the number of windows of the pointer-chasing chain; the source writes it `W`.
> - $\beta$ — the per-window depth bound; the source writes it `B`, and the wiki reserves $B$ for the batch size.
> - $a$ — the index of a window of the chain; the source writes it `j`.
> - $r_a$ — a lower bound on the number of distinct per-window outputs the algorithm must distinguish at window $a$; the source writes it `M_j`.
> - $\tau_a$ — the chain index of the output at the end of window $a$.

## Remarks

- The class is defined to formalize what per-window counting arguments can prove, not to describe every possible lower-bound proof. The source's Remark 3.7 compares this to formalizing "natural proofs" in circuit complexity.
- The source's Theorem 3.6 shows that this whole class saturates at the cache-reachability bound $\lceil k/s\rceil$ when $J m q\geq\log_2 M$; breaking the barrier requires arguments outside this class, as the remarks to that result describe.
