---
type: definition
kind: quantity
summary: The fraction of the additive relations among the training pairs that the learned embeddings reproduce, used to measure how much structure a representation has.
source: "[[liu2022towards]]"
locator: "Section 3.1, Definition 1 and Eq. (3)"
about: ["[[Grokking]]"]
review: draft
---

Consider the addition task on symbols $0, \dots, N-1$, in which symbol $k$ has a learned embedding $E_k \in \mathbb{R}^d$, and let $D$ be the set of pairs $(i, j)$ in the training set. A quadruple $(i, j, i', j')$ is **permissible** if $(i, j) \in D$, $(i', j') \in D$ and $i + j = i' + j'$. For a tolerance $\delta \ge 0$, it is a **$\delta$-parallelogram** in the representation if in addition $\lVert E_i + E_j - E_{i'} - E_{j'} \rVert \le \delta$. The **representation quality index** is the fraction of permissible quadruples that are $\delta$-parallelograms.

> [!notation]
> - $N$ — the number of symbols in the addition task.
> - $E_k$ — the learned embedding vector of symbol $k$.
> - $D$ — the set of pairs in the training set.
> - $\delta$ — the tolerance within which two sums of embeddings count as equal.

## Remarks

The source writes `m` and `n` for the second pair, `\mathbf{E}` for the embedding vector, and `p` for the number of symbols. The index is one when the embeddings are an exact linear function of the symbol and near zero for random embeddings. It is defined for a commutative operation; [[liu2022towards]] use it on addition without modulo with ten symbols.
