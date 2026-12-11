---
type: assumption
summary: Every matrix of rank at most six times the rank of the target is measured with approximately its own squared Frobenius norm, with a constant below one tenth.
axis: data
source: "[[tu2016lowrank]]"
locator: "Definition 3.1 and Theorem 3.2"
uses: ["[[Matrix sensing (definition)]]"]
models: ["[[Matrix sensing]]"]
review: draft
---

The linear measurement operator $\mathcal{A}$ of [[Matrix sensing (definition)|matrix sensing]], with $\mathcal{A}(Z)_i = \langle A_i, Z \rangle$, satisfies the **restricted isometry property** of order $6r$ with constant $\rho_{6r}$ when, for every matrix $Z$ of rank at most $6r$,

$$(1 - \rho_{6r}) \lVert Z \rVert_{\mathrm{F}}^2 \le \sum_{i=1}^{k} \langle A_i, Z \rangle^2 \le (1 + \rho_{6r}) \lVert Z \rVert_{\mathrm{F}}^2 ,$$

and the constant is below one tenth: $\rho_{6r} < 1/10$.

```quote
The map $\mathcal{A}$ satisfies $r$-RIP with constant $\delta_{r}$, if [...] holds for all matrices $\bm{X}\in\mathbb{R}^{n_{1}\times n_{2}}$ of rank at most $r$. [...] Furthermore, assume the mapping $\mathcal{A}$ obeys rank-$6r$ RIP with RIP constant $\delta_{6r}\leq 1/10$.
```

> [!notation]
> - $\rho_{6r}$ — the constant of the restricted isometry property of order six times the rank.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The source states the constant as at most one tenth; this note requires it to be strictly below one tenth, so that the recovery theorem of [[recht2010guaranteed]] and the theorem of [[tu2016lowrank]] both apply.
- The property is of order $6r$ and not of order $r$: the proofs of the results that use it compare two matrices of rank at most $r$, whose difference has rank at most $2r$, and split the error into further pieces of rank at most $3r$, the first two of which together have rank at most $5r$; the property is taken of order $6r$ for the products of these pieces that the analysis forms.
- [[Restricted isometry property of the measurement operator]] states the same property for the mean of the squared measurements, the form in which the landscape theorem of [[bhojanapalli2016global]] uses it. The two differ in the scaling given to the measurement matrices, not in the property: for measurement matrices of unit scale the mean of the squared measurements is the squared norm, and the sum over $k$ of the squared measurements is $k$ times it.
- The constant of order $2r$ is at most the constant of order $6r$, so this condition also gives the property of order $2r$ with a constant below one tenth, in the sum form of this note.
