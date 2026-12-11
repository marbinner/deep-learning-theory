---
type: assumption
axis: regime
summary: The embedding dimension is at least the rank of the matrix being factorized, so that every entry can be reconstructed exactly.
source: "[[Levy and Goldberg (2014)]]"
locator: "Section 3.1"
review: draft
---

The embedding dimension $r$ is large enough that the matrix being factorized can be reconstructed exactly: at least the rank of the [[Shifted pointwise mutual information matrix]], so that the factorized matrix has as many dimensions as it has independent rows and columns. Under this condition each inner product of a word vector and a context vector can be set independently of the others, and the objective separates into one term for each word-context pair.

```quote
For sufficiently large dimensionality $d$ (i.e. allowing for a perfect reconstruction of $M$), each product $\vec w \cdot \vec c$ can assume a value independently of the others. Under these conditions, we can treat the objective $\ell$ as a function of independent $\vec w \cdot \vec c$ terms, and find the values of these terms that maximize it.
```

> [!notation]
> - $r$ — the embedding dimension: the number of entries of each vector.

## Remarks

- The source states the condition in the embedding dimension and uses it to treat the objective as a sum of independent terms (Section 3.1); the same condition is what makes the factorization exact rather than an approximation.
- This is a condition on the size of the model relative to the matrix, not on the algorithm: it says nothing about how the factorization is found.
- The rank of the shifted PMI matrix is at most the smaller of the number of words and the number of contexts, so the condition asks for at least that many dimensions.
