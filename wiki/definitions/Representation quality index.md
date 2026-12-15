---
type: definition
kind: quantity
summary: The fraction of the additive relations among all pairs of symbols that the learned embeddings reproduce, used to measure how much structure a representation has.
source: "[[liu2022towards]]"
locator: "Section 3.1, Definition 1 and Eq. (3)"
about: ["[[Grokking]]"]
review: draft
---

Consider the addition task on symbols $0, \dots, N-1$, in which symbol $k$ has a learned embedding $E_k \in \mathbb{R}^d$, and let $D_0$ be the full set of pairs $(i, j)$ of symbols. A quadruple $(i, j, i', j')$ is **permissible** if $(i, j) \in D_0$, $(i', j') \in D_0$ and $i + j = i' + j'$. For a tolerance $\delta \ge 0$, it is a **$\delta$-parallelogram** in the representation if in addition $\lVert E_i + E_j - E_{i'} - E_{j'} \rVert \le \delta$. The **representation quality index** is the fraction of permissible quadruples that are $\delta$-parallelograms.

```quote
$(i,j,m,n)$ is a $\delta$-parallelogram in the representation $\mathbf{R}\equiv[\mathbf{E}_{0},\cdots,\mathbf{E}_{p-1}]$ if [...] In the following derivations, we can take $\delta$, which is a small threshold to tolerate numerical errors, to be zero. [...] For simplicity, we denote $P_{0}\equiv P_{0}(D_{0})$. Given a representation $\mathbf{R}$, we can check how many permissible parallelograms actually exist in $\mathbf{R}$ within error $\delta$ [...] For brevity we will write $P(\mathbf{R})$, suppressing the dependence on $\delta$. We define the representation quality index (RQI) as [...] A linear representation has ${\rm RQI}=1$, while a random representation (sampled from, say, a normal dstribution) has ${\rm RQI}=0$ with high probability.
```

> [!notation]
> - $N$ — the number of symbols in the addition task.
> - $E_k$ — the learned embedding vector of symbol $k$.
> - $D_0$ — the set of every pair of symbols.
> - $\delta$ — the tolerance within which two sums of embeddings count as equal.

## Remarks

The source writes `m` and `n` for the second pair, `\mathbf{E}` for the embedding vector, and `p` for the number of symbols. The index is one when the embeddings are an exact linear function of the symbol and near zero for random embeddings. It is defined for a commutative operation; [[liu2022towards]] use it on addition without modulo with ten symbols.
