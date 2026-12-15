---
type: assumption
summary: "The key and query matrices of an attention layer start with singular spaces aligned with the optimal tokens and queries of the data, a decomposition the gradient flow preserves."
axis: initialization
source: "[[sheen2024implicit]]"
locator: "Definition 5.1"
review: draft
---

Let the data be a set of $n$ binary-classification sequences meeting the [[Structured attention classification data]] condition, with optimal tokens $x_{i,\mathrm{opt}(i)}$ and queries $z_i$, and let $A$ and $N$ be orthogonal matrices whose columns are the normalized optimal tokens and the normalized queries, so that every normalized optimal token and every normalized query is one of their columns. The key and query matrices $\mathrm{Key}$ and $\mathrm{Qry}$ of an attention layer, each of $d$ rows and $d_e$ columns, satisfy the **alignment property** with respect to the data when

$$\mathrm{Key} = A\, \Gamma\, V^\top, \qquad \mathrm{Qry} = N\, \Delta\, V^\top ,$$

for one orthogonal $V$ and diagonal $\Gamma, \Delta$: the optimal token of each sequence aligns with a left singular vector of $\mathrm{Key}$, its query with a left singular vector of $\mathrm{Qry}$, through the same right singular vectors.

The source's Lemma 5.1 shows that, for data meeting the [[Structured attention classification data]] condition (its Assumption 4), if the initialization of the [[Gradient flow (definition)|gradient flow]] satisfies the alignment property, the flow preserves it for all time: the decompositions hold with time-varying diagonal $\Gamma(t), \Delta(t)$ and fixed $A, N, V$.

> [!notation]
> - $A$ — the orthogonal matrix whose columns are the normalized optimal tokens of the data.
> - $N$ — the orthogonal matrix whose columns are the normalized queries of the data.
> - $V$ — the shared orthogonal matrix of the right singular vectors of $\mathrm{Key}$ and $\mathrm{Qry}$.
> - $\Gamma$ — the diagonal matrix of the singular values of $\mathrm{Key}$.
> - $\Delta$ — the diagonal matrix of the singular values of $\mathrm{Qry}$.
> - $\mathrm{Key}$ — the key matrix of the attention layer, of $d$ rows and $d_e$ columns.
> - $\mathrm{Qry}$ — the query matrix of the attention layer, of $d$ rows and $d_e$ columns.
> - $e$ — the subscript of the expansion dimension $d_e$, the letter the source writes; it is not the base of the natural logarithm, which this wiki writes $\mathrm{e}$.

```quote
(Alignment Property) Under Assumption 4 on the binary classification dataset $\{(X_{i},z_{i},y_{i})\}_{i=1}^{n}$, let $U_{K},U_{Q}\in{\mathbb{R}}^{d\times d}$ be orthogonal matrices such that (20) holds for all $i\in[n]$. We say that the key and query weight matrices $K\in{\mathbb{R}}^{d\times d_{e}}$ and $Q\in{\mathbb{R}}^{d\times d_{e}}$ satisfy the alignment property with respect to $\{(X_{i},z_{i},y_{i})\}_{i=1}^{n}$ if $K$ and $Q$ can be decomposed into the following structure: [...] where $V\in{\mathbb{R}}^{d_{e}\times d_{e}}$ is an orthogonal matrix and $\Lambda_{K},\Lambda_{Q}\in{\mathbb{R}}^{d\times d_{e}}$ are diagonal matrices.
```

## Remarks

- The condition restricts the initialization: it is a condition on the starting key and query matrices with respect to the data, and the flow keeps it once it holds.
- It is exact: the alignment holds only for initializations built from the data this way, and the source's [[Structured attention classification data]] condition is what makes the alignment possible, the optimal tokens and queries spanning the columns of $A$ and $N$. (The writer's reading: a random initialization does not satisfy it; the source does not discuss random initializations.)
- The source states the alignment property as a definition (its Definition 5.1), not as an assumption; this note gives it the form a condition takes when a result assumes it of the initialization. The source writes the key and query matrices as `K` and `Q`, the orthogonal matrices as `U_K` and `U_Q`, the diagonals as `\Lambda_K` and `\Lambda_Q`, and the expansion as `d_e`; this note writes them as $\mathrm{Key}$, $\mathrm{Qry}$, $A$, $N$, $\Gamma$ and $\Delta$, letters that carry no other meaning in the wiki. The definition puts no lower bound on the number of columns $d_e$; the source adds $d_e \ge d$ as a hypothesis of Theorem 5.1.