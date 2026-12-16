---
type: result
summary: Under token-wise separation, consistent labels and polynomial growth, a transformer of width 14 memorizes next-token labels with square-root many parameters.
rigor: proved
kind: theorem
provenance: published
source: "[[kajitsuka2025optimal]]"
locator: "Theorem 4.1 and Remark 4.3"
about: ["[[Memorization capacity of transformers]]"]
assumes: ["[[Transformer with residual attention and feed-forward blocks (definition)]]", "[[Token-wise separated sequences]]", "[[Consistently labeled sequences]]", "[[Polynomial sequence length and separation]]"]
independent-of: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Let there be $n$ input sequences of length $T$, each a matrix in $\mathbb{R}^{d \times T}$, with a next-token label from a finite set of classes for each sequence. Suppose the tokens satisfy [[Token-wise separated sequences|token-wise $(r,\delta)$-separation]] with $r\ge 1$ and $0<\delta\le 1$, the labels satisfy [[Consistently labeled sequences|consistency under permutations]], and the sequence length $T$, the number of classes and $r/\delta$ all grow at most polynomially in $n$ ([[Polynomial sequence length and separation]]). Then there is a [[Transformer with residual attention and feed-forward blocks (definition)|transformer]] of width $14$ and depth $\tilde O(\sqrt n)$ that memorizes the next-token label at the last position of every example, and it has $\tilde O(d+\sqrt n)$ parameters.

```quote
$({\bm{X}}^{(1)},y^{(1)}),\dots,({\bm{X}}^{(N)},y^{(N)})\in\mathbb{R}^{d\times n}\times[C]$ are consistently labeled, in the sense that for any $i,j\in[N]$, we have $y^{(i)}=y^{(j)}$ if [...] ${\bm{X}}^{(1)},\dots,{\bm{X}}^{(N)}$ are token-wise $(r,\delta)$-separated for some $r\geq 1$ and $0<\delta\leq 1$. Then, there exists a Transformer $\mathcal{N}:\mathbb{R}^{d\times n}\to\mathbb{R}^{n}$ with width $14$ and depth $\tilde{O}(\sqrt{N})$ that memorizes the dataset, that is, [...] holds for every $i\in[N]$, as long as $n,C,r\delta^{-1}=N^{O(1)}$ as $N\to\infty$.
```

> [!notation]
> - $r$ — the bound on the Euclidean norm of each token; a positive number, at least one in the theorem that uses this condition.

## Proof

The source proves the result in Appendix B.1.1. The construction first maps each input sequence to a scalar sequence identifier: a scalar feed-forward network with $\tilde O(\sqrt n)$ parameters is chosen so that the sums of its values over the tokens of the $n$ sequences are well separated, using that there is a subset of at most $n$ distinct token values whose occurrence counts distinguish all the sequences (Lemma B.1) and that the tokens are $(r,\delta)$-separated. A single self-attention layer used as an average, together with feed-forward layers, then builds from the sequence identifier and the token vector a context identifier for each token; a final feed-forward network with $\tilde O(\sqrt n)$ parameters maps each context identifier to its label. The depth is $\tilde O(\sqrt n)$, the width is $14$, and Remark 4.3 counts $\tilde O(d+\sqrt n)$ parameters including the token-wise input and output maps.

## Remarks

- The source writes `N` for the number of sequences and `n` for the sequence length; this wiki writes $n$ for the number of training examples and $T$ for the sequence length.
- The construction uses a single self-attention layer only as averaging, with keys and queries set so that the attention averages all tokens; the source concludes that the benefit of self-attention here is parameter sharing rather than the attention pattern (Section 4.2.3).
- The result is about a setting of the parameters, not about whether optimization finds the construction.
- The same paper proves a lower bound matching the $\sqrt n$ dependence up to logarithmic factors in the next-token setting ([[Shattering constant-token sequences needs square-root many parameters]]) and analyzes the sequence-to-sequence setting in its Corollary 4.1 and Theorem 4.3.
