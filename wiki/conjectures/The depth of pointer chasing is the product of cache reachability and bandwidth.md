---
type: conjecture
summary: "For a locality-respecting cache controller in the cache regime, permutation pointer chasing needs depth Omega(ceil(k/s) ceil(log2 M/(J m q)))."
status: open
provenance: published
source: "[[wang2026cache]]"
locator: "Conjecture 3.1"
assumes: ["[[Cache-restricted transformer]]", "[[Permutation pointer chasing]]", "[[Locality-respecting cache controller]]", "[[Cache size at most a quarter of the square root of the domain]]"]
independent-of: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Depth and precision in attention]]"]
review: draft
---

There exist universal constants $c>0$ and $M_0\geq 1$ such that for all $M\geq M_0$, every $(L,J,m,q,s)$-[[Cache-restricted transformer]] with a [[Locality-respecting cache controller]] that solves [[Permutation pointer chasing]] $\mathrm{PC}^{\mathrm{perm}}_{M,k}$ correctly on all inputs with $M\geq 4k$ and with cache size under [[Cache size at most a quarter of the square root of the domain]] satisfies
$$L\geq c\cdot\left\lceil\frac{k}{s}\right\rceil\cdot\left\lceil\frac{\log_2 M}{J m q}\right\rceil.$$
The source writes the number of tokens `n`, the number of heads `H`, the width `m`, the precision `p`, the cache size `s`, the constant $c$ and the threshold `n_0`; this note writes $M$, $J$, $m$, $q$, $s$, $c$ and $M_0$, keeping the source's $s$ and $m$.

```quote
Conjecture 3.1 (Product depth lower bound) . There exist universal constants $c>0$ and $n_{0}\geq 1$ such that for all $n\geq n_{0}$, any $(L,H,m,p,s)$-Cache-Transformer with a locality-respecting cache controller (Definition 4.6) solving $\mathrm{PC}_{n,k}$ correctly on all inputs with $n\geq 4k$ and $s\leq\sqrt{n}/4$ satisfies $$L\;\geq\;c\cdot\left\lceil\frac{k}{s}\right\rceil\cdot\left\lceil\frac{\log_{2}n}{Hmp}\right\rceil.$$ (1) For $s>\sqrt{n}/4$, we conjecture only the unconditional max-bound of Proposition 4.4; whether the product structure extends to this regime is open (see Open Problem 2 in Section 8). Note that in this regime, the cache-reachability factor from Proposition 4.4 is $\lceil(k-1)/s\rceil$ rather than $\lceil k/s\rceil$, a unit-level difference; the strengthening to $\lceil k/s\rceil$ in Lemma 4.16 uses the cycle-structure restriction and therefore applies only in the $s\leq\sqrt{n}/4$ regime.
```

> [!notation]
> - $c$ — a universal positive constant.
> - $M$ — the number of tokens of the input permutation; the source writes it `n`, and the wiki reserves $n$ for training examples.
> - $M_0$ — the universal threshold on $M$; the source writes it `n_0`.
> - $J$, $q$, $s$ — the head count, number of precision bits and cache size of [[Cache-restricted transformer]]; the source writes the head count `H` and the precision `p`.

## Remarks

- The conjecture asserts that cache reachability and per-window bandwidth multiply rather than compete: the cache-reachability factor is $\lceil k/s\rceil$ and the per-window bandwidth factor is $\lceil\log_2 M/(J m q)\rceil$. Its unconditional counterpart is the max-bound of [[Cache reachability and output bandwidth each force depth on pointer chasing]].
- The source's evidence for the conjecture is threefold: the matching upper bound of [[Cache-restricted transformers compute pointer chasing in windowed pointer-doubling depth]] is within a factor $O(J\log s)$; every correct algorithm the source analyzes meets the conjectured bound; and the conjecture holds unconditionally in the sub-regime $s\cdot 2^{m q}<8$ under a query-only controller (Remark 4.13). The gap between the unconditional max-bound and the product bound is one multiplicative factor of either $\lceil\log_2 M/(J m q)\rceil$ or $\lceil k/s\rceil$, whichever is smaller.
- The source's proof strategy is complete modulo the probabilistic step $(\star)$ of Lemma 4.11 in Remark 4.13: for a uniformly random input permutation, bounding the probability that a chain position one step before a window boundary lies in the cache support. The source says establishing this step—either by a second-moment argument or a Yao-principle reduction against an adversarial distribution—would make the conjecture a theorem in the stated regime.
- The conjecture is stated only under the locality-respecting controller and only in the cache regime $s\leq\sqrt{M}/4$; the source lists extending it to large caches, removing locality, and extending it beyond pointer chasing as Open Problems 2, 4 and 9.
