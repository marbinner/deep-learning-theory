---
type: paper
title: "The Polynomial-Time Low-Degree Conjecture is False"
authors: [Songtao Mao]
year: 2026
venue: "arXiv preprint"
arxiv: "2607.20318"
summary: "Refutes the polynomial-time form of the low-degree conjecture: a permutation-invariant graph distribution with zero low-degree advantage through superlogarithmic degree, distinguished from the uniform null after resampling by a rank test."
review: draft
---

## What it shows

The paper disproves the graph-valued, polynomial-time form of Hopkins's low-degree conjecture (Conjecture 1.1 there: bounded advantage of a permutation-invariant planted distribution against the uniform null through degree $(\log M)^{1+c}$ should rule out any polynomial-time test distinguishing the resampled planted distribution from the null; see [[Polynomial-time low-degree conjecture]]).

- For every fixed integer $r\ge 3$ there are constants $c_r>0$ and $\varepsilon_r\in(0,1)$ and a sequence of permutation-invariant distributions $\mu$ on simple graphs on $M$ vertices with the uniform null $\nu$ (each edge present independently with probability $1/2$), such that every marginal of $\mu$ on at most $D_M=\lfloor c_r(\log_2 M)^{r-1}\rfloor$ edges is exactly uniform, so the low-degree advantage is zero through that degree, and a single deterministic rank test running in time $O(M^2)$ strongly distinguishes the [[Resampling noise operator|resampled]] planted distribution $T_\varepsilon\mu$ from $\nu$ for every fixed $\varepsilon\in[0,\varepsilon_r]$ (Theorem 1.2, proved in Section 3).
- The planted distribution evaluates a random alternating bilinear form on the evaluation vectors of points in $\mathbb{F}_2^{q}$, taken from a subspace of the Reed–Muller code of degree $r$ whose nonzero polynomials have small bias (Lemmas 2.2 and 2.4, Section 2.2); the small marginals follow from the linear independence of the evaluation vectors (Proposition 2.6).
- The distinguisher lifts a submatrix of the adjacency matrix by the monomials of degree at most $s=\lfloor\gamma\log_2 M\rfloor$ and computes its rank over $\mathbb{F}_2$: under the null the lifted matrix has full column rank with high probability (Lemma 3.3, using a result on random puncturings of Reed–Muller codes), while under the resampled planted distribution a positive fraction of columns stay untouched and their lifted columns span a space of smaller dimension, so the rank stays deficient (Lemma 3.4).
- A randomized nonuniform algorithm with $O(M\log M+(\log M)^{2r})$ bits of advice samples exactly from $\mu$ in expected polynomial time (Theorem 1.2 and its proof).
- The construction extends to symmetric tensors of any fixed order $P\ge 2$ under resampling noise, and, through a half-normal embedding, to observations with a product standard Gaussian null under Ornstein–Uhlenbeck noise (Section 4). A sublinear-time distinguisher with random access runs in $o(M)$ time (Section 4).

> [!notation]
> - $M$ — the number of vertices of the graph; the source writes it `n`.
> - $c$ — a positive constant in the statement of the conjecture (Conjecture 1.1 of the source).
> - $r$ — a fixed integer, at least 3, chosen before the graph size grows.
> - $\varepsilon$ — the resampling rate of the noise operator.
> - $\mathbb{F}_2$ — the field with two elements, in which the rank of the lifted matrix is computed.
> - $s$ — the degree of the monomial lift of the rank test.
> - $\gamma$ — a constant of the proof that fixes the degree of the lift; the source writes it `sigma`.
> - $P$ — the order of the tensor extension; the source writes it `k`.
> - $q$ — the dimension of the space $\mathbb{F}_2^{q}$ on which the Reed–Muller code is defined, so that $q=\Theta(\log M)$; the source writes it `m`, which the wiki gives to the width.
> - $\mu$ — the planted distribution of the construction; the source writes it `P_n`.
> - $\nu$ — the uniform null distribution; the source writes it `Q_n`.
> - $D$ — the degree of the polynomial used to measure the advantage.
> - $T_\varepsilon$ — the resampling noise operator at rate $\varepsilon$.

## Limits

- The refuted conjecture is the graph-valued, polynomial-time form of Hopkins's conjecture stated in the paper (Conjecture 1.1), with a uniform null and resampling noise at a fixed rate below a constant $\varepsilon_r$ that depends on $r$; the source does not claim to refute every formulation.
- The resampling rate in the distinguisher must be small enough: the noise threshold $\varepsilon_r$ is fixed by the proof, and the test works for every rate in $[0,\varepsilon_r]$ without knowing it (Lemma 3.5).
- The subspace and the evaluation points are chosen by an existence argument, so the sampler uses advice; Section 4 gives an explicit subspace of trace functions that a polynomial-time construction reaches, and leaves open finding a good seed in polynomial time.

