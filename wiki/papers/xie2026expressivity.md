---
type: paper
title: "Expressivity Gains and Frozen-KV Bottlenecks in Looped Transformers"
authors: ["Qizhuo Xie", "Fang Niu", "Jiaxuan He", "Hui Qiu", "Qi Zheng", "Xiangyu Wu", "Bin Chong", "Tieke He"]
year: 2026
venue: "arXiv preprint"
arxiv: "2612.12433"
summary: "Compares standard with frozen-KV looped transformers: standard looping simulates unshared depth, while a frozen KV cache forces k loops on pointer chasing and linearly many on disjointness."
review: draft
---

## What it shows

- Proves that every model in $\mathrm{TF}(T,J,d)$ is simulated identically by a zero-bias looped transformer in $\mathrm{LT}(T,J,(T{+}1)d{+}T)$ (Theorem 1), that $\mathrm{TF}(1,J)\subseteq\mathrm{LT}(2,1)$ under general per-token embeddings (Theorem 2), and that the inclusion is strict, since $\mathrm{LT}(2,1)$ computes Parity under $O(\log i)$ additive positional encodings (Theorems 3 and Corollary 1); with length-dependent PEs, Parity is computed by attention-only $\mathrm{LT}(2,1)$ and by $\mathrm{LT}(2,1)$ with uniform attention (Proposition 2).
- Proves that, under the finite-precision tiled-softmax model, every $T$-loop frozen-KV looped transformer is simulated by an Alice-first $T$-round two-party communication protocol with $O(Jdp)$ bits per round across any input partition (Lemma 1), which forces at least $k$ loops on $k$-hop layered pointer chasing $\mathrm{PC}_{k,M}$ in the regime $T J d p=o(M/k^{2}-k\log M)$ (Theorem 4) and $\Omega(M/(Jdp))$ loops on set disjointness $\mathrm{Disj}_{M}$ (Theorem 6).
- Proves that one constant-width single-head parameter set at precision $p=O(\log(kM))$ computes $\mathrm{PC}_{k,M}$ in $\mathrm{FLT}_{p}(k,1)$ and in $\mathrm{LT}_{p}(\lceil\log_{2}(k{+}1)\rceil,1)$ (Theorem 5), so the loop hierarchies of $\mathrm{FLT}_{p}$ are strict (Corollary 2) and $\mathrm{PC}_{k,M}$ separates LT from FLT for $k\geq 3$ (Corollary 3), while $\mathrm{Disj}_{M}$ is computed by $\mathrm{LT}_{p}(2,1)$ at $p=O(\log M)$ (Theorem 6).
- Proves a hybrid schedule: $T_{1}$ initial LT loops followed by $T_{2}$ frozen-KV loops compute $\mathrm{PC}_{k,M}$ whenever $T_{2}\geq\lfloor k/2^{T_{1}}\rfloor$, at $O(T_{1}s^{2}+T_{2}s)$ total attention cost, where $s$ is the input length (Corollary 4), so each initial LT loop halves the remaining sequential FLT loops.
- Reports controlled experiments: trained $\mathrm{LT}(T,1)$ beats trained $\mathrm{FLT}(T,1)$ on Parity at larger $s$ and on pointer chasing, where FLT drops to near chance once $k$ exceeds $T$ and LT reaches $100\%$ for every $k$ up to one less than two to the power $T$ (Sections 5.1 and 5.2), and verifies every explicit construction at $100\%$ exact accuracy (Section 5.3).

> [!notation]
> - $\mathrm{TF}$, $\mathrm{LT}$, $\mathrm{FLT}$ — the model classes of unshared, standard-looped and frozen-KV looped transformers, indexed as `TF(T,H,d)`, `LT(T,H,d)` and `FLT(T,H,d)` in the source; this note writes the letters upright.
> - $\mathrm{PC}$, $\mathrm{Disj}$ — the two tasks layered pointer chasing and set disjointness, written `$\mathrm{PC}_{k,M}$` and `$\mathrm{Disj}_{M}$` as in the source.
> - $T$ — the number of loops of a looped transformer, as in [[A looped transformer composes n group elements in logarithmic depth]], which records that the wiki reserves $T$ for the maximum training length elsewhere.
> - $J$ — the number of heads of the layer; the source writes it `H`.
> - $s$ — the length of the input sequence, as in [[A nine-layer looped transformer runs SUBLEQ programs]], since the wiki reserves $n$ for the number of training examples.
> - $M$ — the domain size of the pointer-chasing and disjointness tasks; the source writes it `m`, and the wiki's $m$ is the width.
> - $T_{1}$, $T_{2}$ — the numbers of the initial standard loops and of the frozen-KV loops of the hybrid schedule of Corollary 4.

## Limits

The expressivity results of Section 3 and Proposition 3 hold in exact real arithmetic without LayerNorm, with bidirectional attention and tiled softmax whose partial sums combine order-independently; the paper's Limitations section says the constructions with decaying $\Theta(1/n^{2})$ margins need $\Omega(\log n)$-bit precision in hardware, that causal masking is not covered, and that the theorems characterize representational expressivity rather than optimization. Theorem 4's regime $T J d p=o(M/k^{2}-k\log M)$ requires impractically large $M$, so the source itself tests the hop transition at $M=10$ rather than in the theorem's regime. The trained results are experiments on synthetic tasks with small widths, and the source reports training variance on Parity and deep pointer chasing.