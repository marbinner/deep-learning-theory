---
type: definition
kind: object
summary: The relation matrix of a dataset is the symmetric matrix whose entry says whether two examples are known to be semantically related, and the positive pairs of a self-supervised method are its nonzero entries.
axis: data
source: "[[balestriero2022]]"
locator: "Section 2"
review: draft
---

For a set of $n$ examples, the **relation matrix** is the symmetric matrix $G \in \{0, 1\}^{n \times n}$ with $G_{ij} = 1$ if and only if examples $i$ and $j$ are known to be semantically related, and $G_{ii} = 0$ on the diagonal. In self-supervised learning the relation is the one the augmentation creates: two augmented views of the same original example are related, and views of different examples are not, so the nonzero entries of $G$ are the positive pairs that the method trains on.

```quote
Regardless of the loss and method employed, SSL relies on having access to a set of observations i.e. input samples ${\bm{X}}\triangleq[{\bm{x}}_{1},\dots,{\bm{x}}_{N}]^{T}\in\mathbb{R}^{N\times D}$ and a known pairwise positive relation between those samples e.g. in the form of a symmetric matrix ${\bm{G}}\in\{0,1\}^{N\times N}$ where $({\bm{G}})_{i,j}=1$ iff samples ${\bm{x}}_{i}$ and ${\bm{x}}_{j}$ are known to be semantically related, and with $0$ in the diagonal.
```

> [!notation]
> - $G$ — the relation matrix of the dataset, in $\{0, 1\}^{n \times n}$.

## Remarks

- The source writes the number of examples as `N` and the relation matrix as `{\bm{G}}`; this wiki writes $n$ and $G$.
- The source notes that the relation matrix is commonly symmetric but is often not required to be, and that its Theorem 7 covers the non-symmetric case (Section 2 and Figure 3 of the source).
- The relation matrix is the object whose rank the optimal Barlow Twins representation inherits, as [[The optimal Barlow Twins representation has rank at most the rank of the relation matrix]] states.
