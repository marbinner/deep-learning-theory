---
type: result
summary: Covering a feature in a subspace of dimension D_i at least two with at most k active decoder directions needs many atoms when k<D_i, while D_i basis atoms suffice when k≥D_i.
rigor: proved
kind: theorem
provenance: published
source: "[[dalili2026subspace]]"
locator: "Section 3.1, Theorem 1"
assumes: ["[[Multi-dimensional feature supported on a spherical slice]]", "[[Sparse autoencoder (definition)]]"]
independent-of: [target, initialization, algorithm, regime]
review: draft
---

Let feature $i$ satisfy [[Multi-dimensional feature supported on a spherical slice|the local richness condition in a subspace of dimension $D_i \ge 2$]]. For every co-activation budget $k$ with $1 \le k < D_i$, there is a constant $C(D_i,k,\rho) > 0$ such that, for every error $\varepsilon \in (0, r \sin \rho)$, covering the feature slice with activations within distance $\varepsilon$ of the span of at most $k$ decoder directions requires a covering number $c_i^{(k)}(\varepsilon)$ at least $C (r/\varepsilon)^{(D_i-k)/k}$. When $k \ge D_i$, an orthonormal basis of the feature subspace covers the slice with zero error using $D_i$ atoms and no splitting.

```quote
Let $d_{i}\geq 2$ and Assumption 1 hold. For every $1\leq k<d_{i}$, there exists a constant $C:=C(d_{i},k,\rho)>0$ such that, for all $\varepsilon\in(0,t\sin\rho)$, [...] When $k\geq d_{i}$, any orthonormal basis of $\mathcal{V}_{i}$ yields $L_{i}^{(d_{i})}(0)=d_{i}$ with zero error and no splitting.
```

> [!notation]
> - $c_i^{(k)}(\varepsilon)$ — the $k$-sparse covering number of the feature subspace: the least number of unit decoder columns such that every activation of feature $i$ is within $\varepsilon$ of the span of at most $k$ columns.
> - $\varepsilon$ — the allowed reconstruction error of the covering.
> - $C$ — a positive constant depending on $D_i$, the co-activation budget $k$ and the angular radius $\rho$.

## Proof

The source proves Theorem 1 in Section 3.1 by a volume argument on a local angular cap in the feature subspace: a union of subsets of size at most $k$ covers the cap only if the number of subsets is at least on the order of $(r/\varepsilon)^{(D_i-k)/k}$; the full proof is in Appendix E.1.2. An orthonormal basis spans the subspace with $k=D_i$ active directions and has zero error.

## Remarks

The result is geometric: it bounds how many decoder directions a standard sparse autoencoder must allocate to a multi-dimensional feature to reconstruct it within error $\varepsilon$ under a co-activation budget. It does not say that training reaches this covering, nor that features outside the single-feature slice behave the same way; the source extends the covering bound to superposition in its Proposition 1 under a coherence and noise bound. It also does not depend on the sparsity objective, only on the decoder's unit columns and co-activation budget.
