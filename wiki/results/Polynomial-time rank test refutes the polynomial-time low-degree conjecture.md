---
type: result
summary: "For every fixed integer order of a logarithm there is a symmetric planted graph distribution with zero low-degree advantage through that degree that a rank test distinguishes from the uniform null after resampling in polynomial time."
rigor: proved
kind: theorem
provenance: published
source: "[[mao2026polynomial]]"
locator: "Theorem 1.2"
assumes: ["[[A permutation-invariant planted distribution against a uniform null on graphs or tensors]]", "[[A resampled observation of a planted graph or tensor]]"]
uses: ["[[Low-degree likelihood ratio]]", "[[Resampling noise operator]]"]
independent-of: [target, architecture, initialization, objective, regime]
shows: []
quantity: []
models: []
architectures: []
contradicts: ["[[Polynomial-time low-degree conjecture]]", "[[Low-degree hardness prediction]]"]
about: ["[[Low-degree polynomial method]]"]
review: draft
---

For every fixed integer $J\ge 3$ there are a constant $c_J>0$ and a resampling rate $\varepsilon_J\in(0,1)$, and a sequence of permutation-invariant distributions $\mu$ on simple graphs on $M$ vertices with the uniform null $\nu$ (each edge present independently with probability $1/2$), such that with the degree $D_M=\lfloor c_J(\log_2 M)^{J-1}\rfloor$ the following hold. (1) For all sufficiently large $M$, every marginal of $\mu$ on at most $D_M$ edges is exactly uniform, so the low-degree advantage of $\mu$ against $\nu$ is zero through that degree: the projection of the likelihood ratio onto degree $v$ is the constant $1$, so $\lVert\Lambda^{\le v}-1\rVert_{L^2(\nu)}=0$ for every degree $v\le D_M$. (2) A single deterministic algorithm running in time $O(M^2)$ strongly distinguishes the [[Resampling noise operator|resampled]] planted distribution $\mathsf{T}_{\varepsilon}\mu$ from $\nu$ for every fixed resampling rate $\varepsilon\in[0,\varepsilon_J]$: it lifts a submatrix of the adjacency matrix by the monomials of degree at most $s=\lfloor\gamma\log_2 M\rfloor$ and declares planted when the lifted matrix has dependent columns. A randomized nonuniform algorithm with $O(M\log M+(\log M)^{2J})$ advice bits also samples exactly from $\mu$ in expected polynomial time.

> [!notation]
> - $M$ — the number of vertices of the graph; the source writes it `n`.
> - $J$ — the order of the tensor; the source writes it `k`, which this wiki reserves for a count.
> - $c$ — a positive constant depending on $J$; the source writes it `c_{r}`.
> - $\varepsilon$ — the resampling rate of the noise operator.
> - $\gamma$ — a constant of the proof that fixes the degree of the monomial lift; the source writes it `sigma`.
> - $s$ — the degree of the monomial lift of the rank test.
> - $v$ — a polynomial degree at most $D_M$; the source writes it `d`.
> - $q$ — the dimension of the space $\mathbb{F}_2^{q}$ on which the Reed–Muller code is defined, so that $q=\Theta(\log M)$; the source writes it `m`, which the wiki gives to the width.
> - $\mathbb{F}_2$ — the field with two elements, in which the evaluation vectors live.
> - $\mathsf{T}_\varepsilon$ — the resampling noise operator of the source, at rate $\varepsilon$; the source writes it `\mathsf{T}`.

```quote
For every fixed integer $r\geq 3$, there are constants $c_{r}>0$ and $\varepsilon_{r}\in(0,1)$, and a sequence of permutation-invariant distributions $\mathbb{P}_{n}$ on $\{0,1\}^{\mathcal{E}_{n}}$ such that, for

$$D_{n}=\left\lfloor c_{r}(\log_{2}n)^{r-1}\right\rfloor,$$

the following statements hold.

[...]

- 1.

For all sufficiently large $n$, every marginal of $\mathbb{P}_{n}$ on at most $D_{n}$ edges is exactly uniform; in particular, $\mathop{\mathsf{Adv}}_{\leq D_{n}}(\mathbb{P}_{n},\mathbb{Q}_{n})=0$.

- 2.

A single deterministic algorithm running in time $O(n^{2})$ strongly distinguishes $\mathsf{T}_{\varepsilon}\mathbb{P}_{n}$ from $\mathbb{Q}_{n}$ for every fixed $\varepsilon\in[0,\varepsilon_{r}]$.
```

## Proof

The source proves Theorem 1.2 in Section 3. The planted distribution $\mu$ evaluates a random alternating bilinear form on the evaluation vectors of $M$ points of $\mathbb{F}_2^{q}$ under a subspace of the Reed–Muller code of degree $J$ whose nonzero polynomials have small bias; the evaluation vectors have no short linear dependence, so the endpoints of any small set of edges carry independent evaluation vectors and the edges are independent uniform bits (Lemma 2.4, Proposition 2.6). Under the null the columns of the lifted matrix are random columns of the generator matrix of the Reed–Muller code of degree $s$ on the anchor coordinates, and have full column rank with high probability (Lemma 3.3, from Lemma 3.1, a result of Bhandari et al. on random puncturings of Reed–Muller codes). Under the resampled planted distribution enough columns stay untouched that their lifted columns lie in the evaluation space of a smaller Reed–Muller code, so the rank is deficient with high probability (Lemma 3.4). Gaussian elimination on the lifted matrix runs in time $o(M^2)$ (proof of Theorem 1.2).

## Remarks

- The paper states the conjecture it refutes (Conjecture 1.1 there, the graph-valued polynomial-time form of Hopkins's conjecture) with a uniform null, permutation invariance of the planted distribution, and resampling noise at a fixed rate; this note's conjecture is the same statement in the wiki's notation, [[Polynomial-time low-degree conjecture]].
- The source writes the number of vertices as `n`, the degree parameter as `r`, the resampling rate as `\varepsilon`, and the resampling operator as `\mathsf{T}`; this note writes $M$, $J$ and $\varepsilon$, because $n$ is the number of training examples in this wiki, and writes the resampling operator as $T_\varepsilon$, as the wiki does in [[Resampling noise operator]]; the source's own italic $T$ is the number of anchor vertices of the rank test, a different symbol. The degree here is $D_M=\lfloor c_J(\log_2 M)^{J-1}\rfloor$ for a $J\ge 3$ that is fixed before $M$ grows, so it grows faster than any power of $\log M$; the zero advantage covers every degree up to it.
- The resampling rate for which the rank test works is small enough: it must lie below the constant $\varepsilon_J$ of the theorem, whose value the proof fixes (Lemma 3.5). The test itself does not use the rate and works for every rate in $[0,\varepsilon_J]$.
- The construction uses the algebraic structure of Reed–Muller codes, which survives resampling: after the lift, the untouched columns of the planted distribution still lie in a low-dimensional space of polynomials. The source writes that a repaired conjecture should exclude such structure when it remains efficiently detectable after resampling, and leaves finding natural assumptions that do so open (Section 4).
- The counterexample extends to symmetric tensors of any fixed order under resampling noise, and to a product standard Gaussian null under Ornstein–Uhlenbeck noise (Section 4 of [[mao2026polynomial]]).