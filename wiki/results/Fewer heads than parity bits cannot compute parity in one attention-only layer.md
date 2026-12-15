---
type: result
summary: "In the one-layer attention-only Boolean-computation model, no J-head instance computes (J+1)-bit parity, whatever its embedding, dimension and precision: J+1 heads are needed."
rigor: proved
kind: theorem
provenance: published
source: "[[rajaraman2026head]]"
locator: "Theorem 1"
assumes: ["[[One-layer attention-only Boolean computation]]"]
independent-of: [data, initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Under [[One-layer attention-only Boolean computation|one-layer attention-only Boolean computation]] — one layer, attention-only, reading $N$ bits as a token sequence with a query token, computing exactly, with unbounded embedding dimension and numerical precision — let $J$ be the number of heads, as [[Multi-head attention]] declares the count of a layer's heads. Then no choice of query, key and value vectors, of output weights and of positive softmax scales, in any dimension and at any precision, computes $(J+1)$-bit parity on all inputs: the decision statistic of any $J$-head model is a sum of terms, each of which misses at least one parity bit, so its parity-weighted sum vanishes on every input, and it cannot be positive exactly on the odd-weight inputs. The same obstruction gives a $(J+1)$-head lower bound for the $J$-ESP task and for the $(J+1)$-hop induction-head task of Appendices B and C.

```quote
We prove that $k$ heads cannot compute $(k{+}1)$-bit parity, and give a matching construction in which $k$ heads compute $k$-bit parity. Hence $m$-bit parity needs exactly $m$ heads, [...] the head-count classes form a strictly increasing chain [...] that separates at every single head. The lower bound is unconditional: it holds at unbounded embedding dimension and unbounded numerical precision.
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `k`, which this wiki gives to a further index or a count.

## Proof

The source's proof has two steps (Section 3). Step 1 clears the positive softmax denominators, writing each term of the decision statistic as an inner product with the difference of two output directions; Step 2 weights the statistic by the parity $(-1)^{\sum_i x_i}$ of the input and sums over the $2^{k+1}$ inputs: every term of the sum contains a factor $(1 - (-1)^{x_i})$ for some position $i$ — the term of head $j$ is missing the interaction with the output direction of position $i$ when $j \ne i$ — and the total is zero, contradicting the required sign pattern.

## Remarks

- The bound is unconditional in the analog resources: it holds for every embedding and every precision, which the source contrasts with one-layer lower bounds that restrict precision or dimension.
- The matching construction of [[As many heads as parity bits compute parity in one attention-only layer]] shows the bound is tight: $J+1$ heads compute $(J+1)$-bit parity, so the head count is the exact resource.
- The source's related work names the closest prior parity lower bounds — Kozachinskiy, Steifer and Wałęga, and Hsu — as establishing that parity is hard for one layer without an exact head threshold.