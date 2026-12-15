---
type: paper
title: "How Much Cache Does Reasoning Need? Depth-Cache Tradeoffs in KV-Compressed Transformers"
authors: ["Xiao Wang"]
year: 2026
venue: "arXiv preprint"
arxiv: "2604.17935"
summary: "Studies the depth needed to solve k-hop pointer chasing with finite precision and a bounded KV cache, proving a max-bound lower bound, a matching upper bound, and a barrier for counting lower bounds, and conjecturing a product lower bound."
review: draft
---

## What it shows

- Defines the cache-restricted transformer: $L$ layers, $J$ heads, width $m$, $q$-bit finite-precision state, and a shared cache of at most $s$ tokens at each layer chosen from the preceding layer's representations (Definition 2.1). It studies permutation pointer chasing on a permutation of $M$ tokens plus a query token at position $0$ (Definition 2.4).
- Conjectures a product depth lower bound (Conjecture 3.1): for a locality-respecting cache controller (Definition 4.6), when $M\geq 4k$ and $s\leq\sqrt{M}/4$, every model solving the task has depth $L=\Omega(\lceil k/s\rceil\cdot\lceil\log_2 M/(J m q)\rceil)$.
- Proves unconditionally the max-bound $L\geq\max(\lceil(k-1)/s\rceil,\lceil\log_2 M/(J m q)\rceil)$ (Proposition 4.4), and a matching upper bound $L=O(\min(k,\lceil k/s\rceil\lceil\log_2(2s)\rceil)\cdot\lceil\log_2 M/(m q)\rceil)$ by windowed pointer doubling (Theorem 3.2).
- Proves a bandwidth barrier (Theorem 3.6): any per-window distinguishability counting argument (Definition 3.5) cannot prove more than the cache-reachability bound $\lceil k/s\rceil$ when $J m q\geq\log_2 M$, because the per-window output lies in $[M]$.
- Isolates the remaining proof gap as the probabilistic step $(\star)$ in Remark 4.13 for adaptive cache traces, gives partial unconditional progress in the sub-regime $s\cdot 2^{m q}<8$ under a query-only controller, and lists nine open problems in Section 8.
- Analyzes the joint success probability of windowed pointer doubling under random cache selection: for oblivious caches it is at most $s/(M - T)$ to the power $T$ plus a cubic error term (Theorem 3.8), and for adaptive locality-respecting caches it is $s/M$, matched by a chain-tracking controller (Theorem 3.9), giving the separation of Corollary 3.10.

> [!notation]
> - $J$ — the number of attention heads; the source writes `H`.
> - $q$ — the number of bits per coordinate; the source writes `p`, and the wiki reserves $p$ for the number of trainable parameters.
> - $s$ — the number of cached tokens per layer; the source writes `s`.
> - $M$ — the number of tokens and the size of the permutation domain; the source writes `n`, and the wiki reserves $n$ for the number of training examples.
> - $\mathrm{PC}^{\mathrm{perm}}_{M,k}$ — permutation pointer chasing on $M$ tokens and $k$ hops; the source writes `PC_{n,k}`.
> - $T$ — the number of stages of the windowed pointer-doubling error analysis of Theorems 3.8 and 3.9; the source writes it `T`.

## Limits

The model assumes hard cache boundaries that delete evicted key-value pairs, finite-precision quantization of weights and representations, and a locality-respecting cache controller; the source's Limitations and Remarks say soft compression, infinite-precision models, and controllers that read representations outside the cache are not covered. The product bound of Conjecture 3.1 is not proved: the proof strategy depends on the unproven step $(\star)$ of Lemma 4.11, and it is stated only for $s\leq\sqrt{M}/4$ and $M\geq M_0$. In standard LLM configurations with $J m q\geq\log_2 M$ the conjectured bandwidth factor equals one, so the depth bound reduces to the unconditional cache-reachability bound $\lceil k/s\rceil$; the paper proves that counting arguments cannot improve this in that regime. The lower bounds are representational, not about what training finds, and the experiments hardcode explicit weights on the 16-token task rather than training models.
