---
type: paper
title: "InfoFlow: A Framework for Multi-Layer Transformer Analysis"
authors: [Penghao Yu, Haotian Jiang, Zeyu Bao, Qianxiao Li]
year: 2026
venue: "arXiv"
arxiv: "2605.17930"
summary: "Proposes InfoFlow, an information-set framework for multi-layer transformers, with a depth separation and experiments on head counts for two-layer retrieval targets."
review: draft
---

## What it shows

> [!notation]
> - $h$ — the number of heads of a layer; the source writes it `h_l` for layer $l$.
> - $T$ — the length of the input sequence; the source writes it `T`.
> - $D$ — the intrinsic dimension of a retrieval target; the source writes it `D`.
> - $E$ — the total embedding dimension of a layer; the source writes it `E_{l+1}` at layer $l+1$.
> - $\varepsilon$ — the approximation tolerance; the source writes it `\epsilon`.

- Setting: an $L$-layer Transformer with residual connections, $h_l$ heads in layer $l$, a stated per-head embedding dimension, total embedding dimension equal to the product of the head count and per-head dimension, and a two-layer feed-forward network between layers, reading a sequence of $T$ tokens to one output vector (Section 3).
- Theorem 1 (informal), proved formally as Theorem 4: there is a target function on token sequences in $[-1,1]^3$ such that a single-layer transformer with a given number of heads and per-head dimension needs a parameter count $\Omega(\varepsilon^{-k})$ with $k$ growing linearly in $T$, while for every $\varepsilon>0$ a two-layer transformer with one head per layer and per-head dimension $6$ needs at most $O(\varepsilon^{-1})$ parameters. The two-layer construction uses the first layer to retrieve neighbors and the second to aggregate them.
- Theorem 2 (informal), proved formally as Theorem 5: approximating the $k$-th largest value of a sequence with one softmax attention head and a bounded feed-forward decoder to tolerance $\varepsilon$, for $k\ge 2$, requires a parameter count exponential in $T$ divided by the head dimension.
- InfoFlow: the framework assigns each position and layer a set of input positions whose information is accessible, updates it under max-position retrieval, global aggregation and specific-position retrieval, and charges an encoding-decoding parameter cost $O(\varepsilon^{1-|I(t,l+1)|d/E_{l+1}})$ that grows exponentially in $|I(t,l+1)|d/E_{l+1}$, the set size times the token dimension over the embedding dimension (Section 5). It recovers the one-layer bounds of [[yu2025effect]] and is used to make predictions for two-layer targets (Section 6).
- Section 6.1, pairwise retrieval target of [[Pairwise retrieval target]]: Proposition 1 (informal) predicts that a two-layer transformer with only max-position aggregation needs $h_1\ge D$ first-layer heads and that $(D,D)$ heads suffice. In experiments with $D\in\{2,\dots,6\}$, $T=64$ and token dimension $d=4$, the $(D,D)$ head configuration has validation normalized mean squared error two to three orders of magnitude lower than $(D-1,D)$ and $(D,D-1)$ for $D\le 4$, about one order of magnitude lower at $D=5$, and lower also at $D=6$; the result note is [[A two-layer transformer needs D heads in each layer to learn a pairwise retrieval target]].
- Appendix C.1 trains two-layer transformers on the generalized $D$-retrieval target with $D=6$ in the $(6,6)$, $(5,5)$ and $(5,6)$ head configurations and measures recovery of the argmax token from each head's post-attention state; recovery improves most when $h_1\ge D$.

## Limits

- The multi-layer predictions of InfoFlow, including Proposition 1 for the pairwise target, are informal propositions of a coarse-grained framework and are not theorems; the formal depth separation of Theorem 4 is for one target only, not for the generalized $D$-retrieval class or a general head-count threshold.
- The Section 6.1 experiment is on the [[Pairwise retrieval target]], whose Dimension and Order of Comparison are both $2$, not on the generalized $D$-retrieval target of [[yu2025effect]], whose Order of Comparison is $1$. It tests only the three head configurations $(D,D)$, $(D-1,D)$ and $(D,D-1)$, not the boundary $L\cdot h=D$ for larger depth or lower head counts.
- The Appendix C.1 experiment on the generalized $D$-retrieval target tests $(6,6)$, $(5,5)$ and $(5,6)$ at $D=6$ and reports argmax recovery rather than approximation error; it does not test head counts below $D/2$ for two layers.
- The source notes that its parameter-cost law ignores the rank of attention weight matrices, that its propagation modes are motivated by synthetic tasks, and that the framework applies to retrieval targets whose active index set does not grow with $T$ (Section 7).
