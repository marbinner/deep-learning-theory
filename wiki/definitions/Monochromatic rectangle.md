---
type: definition
kind: object
summary: A product set of input pairs of a two-party function on which the function takes a single value; a 0-rectangle or 1-rectangle when that value is 0 or 1.
source: "[[roughgarden2015communication]]"
locator: "Section 4.2.4 and Section 5.2"
review: draft
---

Let $g : \mathcal{U} \times \mathcal{Z} \to \{0,1\}$ be a two-party function, written as a matrix whose rows are the inputs $u \in \mathcal{U}$ and whose columns are the inputs $v \in \mathcal{Z}$. A **rectangle** is a set $\mathcal{R} = \mathcal{P} \times \mathcal{Q}$ with $\mathcal{P} \subseteq \mathcal{U}$ and $\mathcal{Q} \subseteq \mathcal{Z}$; it is **monochromatic** if $g$ takes the same value on every pair in $\mathcal{R}$, and then it is a **0-rectangle** or a **1-rectangle** according to that value.

```quote
A rectangle just means a subset of the input space $X\times Y$ that can be written as a product. [...] In general, a subset $S\subseteq X\times Y$ is a rectangle if and only if it is closed under “mix and match,” meaning that whenever $(\mathbf{x}_{1},\mathbf{y}_{1})$ and $(\mathbf{x}_{2},\mathbf{y}_{2})$ are in $S$, so are $(\mathbf{x}_{1},\mathbf{y}_{2})$ and $(\mathbf{x}_{2},\mathbf{y}_{1})$ (see the Exercises). [...] In Figure 4.3, we can clearly see an additional property of all of the rectangles — with respect to the matrix in (4.1), every rectangle is monochromatic, meaning all of its entries have the same value. This is true for any protocol that correctly computes a function $f$.
```

> [!notation]
> - $\mathcal{R}$ — a rectangle $\mathcal{P} \times \mathcal{Q}$ of input pairs.
> - $\mathcal{P}$, $\mathcal{Q}$ — subsets of Alice's and Bob's input sets.
> - $\mathcal{U}$, $\mathcal{Z}$ — the finite sets of inputs held by Alice and Bob.
> - $u$, $v$ — the inputs held by Alice and Bob.
> - $g$ — the function $g : \mathcal{U} \times \mathcal{Z} \to \{0,1\}$ that the two players compute.

## Remarks

- The source writes a rectangle `S` in its general definition, with rows indexed by `X` and columns by `Y` in its matrix examples; here the rectangle is $\mathcal{R}$ and the two sets are $\mathcal{P}$ and $\mathcal{Q}$, because $R$ is the risk, $I$ the identity matrix and `J` the number of heads in other notes.
- Every transcript of a deterministic protocol induces a monochromatic rectangle, and these rectangles partition the input matrix ([[Every transcript of a deterministic protocol is a monochromatic rectangle]]).
