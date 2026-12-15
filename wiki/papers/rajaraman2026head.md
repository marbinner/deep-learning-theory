---
type: paper
title: "The Head Complexity of Boolean Functions in Single-Layer Attention"
authors: [Rajmohan Rajaraman, Ravi Sundaram, Amanuel Tesfaye]
year: 2026
venue: "arXiv"
arxiv: "2609.04046"
summary: 'Makes the number of parallel heads of a one-layer attention-only transformer a complexity measure for Boolean functions: an exact per-head parity hierarchy, and a universal Omega(2^N / N^2) head lower bound for almost all N-bit functions.'
review: draft
---

## What it shows

> [!notation]
> - $J$ — the number of heads of the one-layer model; the source writes it `k`, which this wiki gives to a further index or a count.
> - $N$ — the arity of the Boolean function, the number of input bits; the source writes it `n`, which this wiki gives to the number of training examples.
> - $q$ — the size of the output alphabet of the tasks of Appendices B and C; the source writes it `q`, as this wiki does. In the binary tasks of the paper the source has `q = L = 2`, with `L` the number of output labels.

- Study model: a one-layer, attention-only transformer that reads a Boolean input of $N$ bits as the token sequence $x_1\cdots x_N\,?$ and predicts one output bit at the query token `?`; the embedding dimension, the numerical precision and every other resource are unbounded except the number $J$ of heads, whose outputs sum to form the decision statistic (Section 2).
- Theorem 1: no $J$-head instance of the model computes $(J+1)$-bit parity, for any embedding, any dimension and any precision — the proof clears the softmax denominators and shows the decision statistic is a sum of terms each missing at least one parity bit, so its parity-weighted sum is zero. The same obstruction gives a $(J+1)$-head lower bound for $J$-ESP and for the $(J+1)$-hop induction-head task (Appendices B, C).
- Theorem 2: $J$ heads suffice for $J$-bit parity — a matching construction whose head denominators grow with the Hamming weight of the input and whose coefficients follow a partial-fraction choice. Together the two theorems make every inclusion of the head-count classes strict: $(J+1)$-bit parity is computable with $J+1$ heads and not with $J$.
- Theorem 3 (dimension compactness) and Theorem 4 (precision compactness): any realizable function has a realization with embedding dimension at most $qN+1$ and rational weights whose bit-length is a fixed power of two in the number of variables $O(J\texttt{L}qN)$, with `L` the number of output labels; for a Boolean function the source counts $\texttt{L}=2$ and $q=2$ and writes the count as $O(JN)$. The continuous resources collapse to the discrete data of the task.
- Theorem 5 (monomial vote): every Boolean function of $N$ bits is computed by an additive model with at most $2^{N}$ heads, dimension $O(N)$ and $O(N)$-bit parameters.
- Theorem 7 (universal lower bound): a one-layer $J$-head model with any joint embedding computes at most $2^{O(JN^{2})}$ Boolean functions, so a $1-o(1)$ fraction of all $2^{2^{N}}$ Boolean functions need $\Omega(2^{N}/N^{2})$ heads even with unbounded dimension and precision; via Warren's sign-pattern bound, the counting argument is blind to both analog resources.
- The bounds meet to within a polynomial factor of $N$ (Remark 6); the Conclusion names the open problems: an explicit family with exponential head complexity, closing the gap between the $\Omega(2^{N}/N^{2})$ lower bound and the $2^{N}$ upper bound, and an explicit function that forces depth ($2^{\Omega(N)}$ heads in one layer of an $O(1)$-layer network).

## Limits

- The model is one layer, attention-only, reading a Boolean string with a dedicated query token; the paper does not state results for full transformers, for trained models, or for approximation (as opposed to exact computation).
- The universal lower bound is a counting argument and produces no explicit witness; the exact worst-case head complexity of a single layer is known only within a polynomial gap in $N$.
- The parity hierarchy is exact for the model of Section 2; the paper's Theorem 8 shows its two read-outs compute the same Boolean functions at every head count, but the hierarchy is stated for exact computation, not for approximation within a tolerance.
