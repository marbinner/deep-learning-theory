---
type: assumption
summary: "An attention classification data set in which the optimal tokens and queries of different sequences are orthogonal, each query is parallel to its optimal token, and the non-optimal tokens pair up along the optimal token."
axis: data
source: "[[sheen2024implicit]]"
locator: "Assumption 4"
review: draft
---

The data is a set of $n$ binary-classification sequences, each a list of tokens with an optimal token and a query. The **structured data** condition holds when three properties hold:

1. The optimal tokens of different sequences are orthogonal, and so are the queries.
2. The query of each sequence is parallel to its optimal token: the inner product of the two reaches the product of their norms.
3. The non-optimal tokens of each sequence can be paired so that each pair has an equal projection on the optimal token and a sum that points along the optimal token: each pair has a constant with absolute value below one of its own, such that the two tokens of the pair differ by a vector orthogonal to the optimal token and add up to a multiple of the optimal token.

The source states the three properties as formulas in its notation: for all sequences $i \ne j$, $x_{i,\mathrm{opt}(i)}^\top x_{j,\mathrm{opt}(j)} = 0$ and $z_i^\top z_j = 0$; for all $i$, $|x_{i,\mathrm{opt}(i)}^\top z_i| = \lVert x_{i,\mathrm{opt}(i)} \rVert_2 \lVert z_i \rVert_2$; and for each $i$ the non-optimal tokens pair up, each pair with a constant $c \in [-1, 1)$ and $x_{i,\mathrm{opt}(i)}^\top (x_{i,l_{2k-1}} - x_{i,l_{2k}}) = 0$, $x_{i,l_{2k-1}} + x_{i,l_{2k}} = 2c\, x_{i,\mathrm{opt}(i)}$.

> [!notation]
> - $z_i$ — the query of sequence $i$.
> - $c$ — the constant of one pair of the pairing of the non-optimal tokens of a sequence, with absolute value below one; each pair has its own.

```quote
The binary classification data $\{(X_{i},z_{i},y_{i})\}_{i=1}^{n}$ satisfies the following properties: [...] In the above assumption, condition (i) states that the optimal tokens of different sequences are orthogonal to each other, and the query tokens are also orthogonal to each other. Condition (ii) states that for each sequence, the query token and the optimal token are parallel. In addition, condition (iii) implies that for each sequence, the non-optimal tokens can be paired such that their projections onto the optimal token are equal, and their sum is in the direction of the optimal token.
```

## Remarks

- The condition restricts the data only, and it is exact: the orthogonality, the parallelism and the pairing hold with equality. (The writer's reading: exact equalities of this kind hold for a random data set with probability zero, but the source does not say so.) The source introduces it because the dynamics of the individual entries of the key and query matrices then exhibit intricate dependencies on other entries and data, making the analysis more challenging without it.
- The pairing in the third property needs the number of non-optimal tokens of each sequence to be even; the source writes the pairing index up to $(L-1)/2$.
- The source uses the orthogonality of the optimal tokens and queries to define the [[Aligned key-query initialization|alignment property]] of the key and query matrices with respect to the data (its Definition 5.1), which the flow preserves once the initialization has it.