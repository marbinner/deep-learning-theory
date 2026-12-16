---
type: conjecture
summary: "The graph-valued polynomial-time form of Hopkins's low-degree conjecture: bounded low-degree advantage of a permutation-invariant planted distribution rules out polynomial-time distinction after resampling."
status: refuted
provenance: published
source: "[[mao2026polynomial]]"
locator: "Conjecture 1.1"
assumes: ["[[A permutation-invariant planted distribution against a uniform null on graphs or tensors]]", "[[A resampled observation of a planted graph or tensor]]"]
uses: ["[[Low-degree likelihood ratio]]", "[[Resampling noise operator]]"]
independent-of: [target, architecture, initialization, objective, regime]
models: []
architectures: []
about: ["[[Low-degree polynomial method]]"]
review: draft
---

Let $M$ be the number of vertices, let $\nu$ be the uniform distribution on $\{0,1\}^{\binom{M}{2}}$, the edges of the complete graph on $M$ vertices, and let $\mu$ be a distribution on the same space that is invariant under every relabeling of the vertices. Suppose there are a constant $c>0$ and integers $D_M\ge(\log M)^{1+c}$ such that the degree-$D_M$ [[Low-degree likelihood ratio|low-degree advantage]] is bounded: $\lVert\Lambda^{\le D_M}-1\rVert_{L^2(\nu)}=O(1)$, where $\Lambda^{\le D_M}$ is the projection of the likelihood ratio of $\mu$ against $\nu$ onto the polynomials of degree at most $D_M$. Then for every fixed resampling rate $\varepsilon\in(0,1)$, no polynomial-time test strongly distinguishes the [[Resampling noise operator|resampled]] planted distribution $T_\varepsilon\mu$ from $\nu$: the two error probabilities cannot both tend to zero.

> [!notation]
> - $M$ — the number of vertices of the graph; the source writes it `n`.
> - $c$ — a positive constant in the exponent of $\log M$.
> - $\varepsilon$ — the resampling rate of the noise operator.
> - $\Lambda$ — the likelihood ratio of $\mu$ to $\nu$, $\Lambda=\mathrm{d}\mu/\mathrm{d}\nu$; its projection $\Lambda^{\le D}$ is the degree-$D$ low-degree likelihood ratio.

```quote
Let $\mathbb{Q}_{n}$ be the uniform distribution on $\{0,1\}^{\binom{n}{2}}$, and let $\mathbb{P}_{n}$ be a distribution on the same space that is invariant under every relabeling of the $n$ vertices. Suppose that there are a constant $c>0$ and integers $D_{n}\geq(\log n)^{1+c}$ such that

$$\mathop{\mathsf{Adv}}_{\leq D_{n}}(\mathbb{P}_{n},\mathbb{Q}_{n})=O(1).$$

Then, for every fixed resampling rate $\varepsilon\in(0,1)$, no polynomial-time test strongly distinguishes $\mathsf{T}_{\varepsilon}\mathbb{P}_{n}$ from $\mathbb{Q}_{n}$.
```

## Remarks

- The source states this conjecture as Conjecture 1.1 and attributes it to Conjecture 2.2.4 of Hopkins's PhD thesis, as expressed in terms of low-degree advantage. The source writes the number of vertices as `n` and the planted and null distributions as `\mathbb{P}_{n}` and `\mathbb{Q}_{n}`; this note writes $M$, $\mu$ and $\nu$, and the advantage as `\mathsf{Adv}_{\leq D_{n}}(\mathbb{P}_{n},\mathbb{Q}_{n})`, defined as the $L^2$ norm of the projection of the likelihood ratio of the planted onto the null minus the constant $1$.
- Buhai et al. 2025 refute the quasi-polynomial-time form of the same conjecture in its tensor version: their Theorem 2.1 gives a distribution with zero degree-$M^{1-6\varepsilon}$ advantage that a quasi-polynomial-time test distinguishes after resampling (see [[Quasi-polynomial distinguisher refutes the low-degree conjecture]]).
- [[Polynomial-time rank test refutes the polynomial-time low-degree conjecture]] refutes this conjecture as stated.