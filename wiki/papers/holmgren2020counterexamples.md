---
type: paper
title: "Counterexamples to the Low-Degree Conjecture"
authors: [Justin Holmgren, Alexander S. Wein]
year: 2020
venue: "arXiv preprint"
arxiv: "2004.08454"
summary: "Refutes the formal low-degree conjecture of Hopkins for real-valued observations under the resampling noise operator, and gives a binary counterexample showing the symmetry assumption cannot be dropped."
review: draft
---

## What it shows

The paper states the formal low-degree conjecture of Hopkins (Conjecture 2.1): for a product null distribution $\nu$ on $N$ coordinates and a distribution $\mu$ that is permutation-invariant and nearly independent up to a degree slightly larger than $\log$, no polynomial-time test distinguishes the resampled planted distribution $T_\delta\mu$ from $\nu$. It refutes this statement in the real-valued case (Theorem 3.1), and shows that the symmetry assumption in a weaker conjecture without symmetry cannot be dropped (Theorem 3.4).

- For real-valued observations with $\nu$ the uniform distribution on $[0,1]^N$, there exists a permutation-invariant distribution $\mu$ that is $\Omega(n)$-wise independent with respect to $\nu$, and a polynomial-time test distinguishes $T_\delta\mu$ from $\nu$ for some $\delta>0$ (Theorem 3.1). The construction encodes pairs of a code index and a field symbol in each real coordinate, using a Reed–Solomon code; the resampling noise leaves enough coordinates untouched to decode (Section 5.1).
- The counterexample exploits the resampling noise operator $T_\delta$, which replaces a $\delta$ fraction of coordinates by fresh draws and leaves many encoded blocks untouched. The paper proposes instead an operator that adds noise to every coordinate, such as the Ornstein–Uhlenbeck operator when $\nu$ is Gaussian (Remark 3.3).
- For binary observations with $\nu$ the uniform distribution on $\{0,1\}^N$, the paper gives a distribution $\mu$ that is $\Omega(n)$-wise independent with respect to $\nu$ and a polynomial-time test that distinguishes $T_\delta\mu$ from $\nu$, without permutation invariance (Theorem 3.4), so the symmetry assumption cannot be dropped.

## Limits

- The paper does not claim to refute the low-degree framework as a method for predicting hardness of natural problems; it says its counterexamples aim to clarify what noise and symmetry conditions the conjecture needs (Abstract and Section 1).
- Theorem 3.1 assumes a standard model of finite-precision arithmetic over the reals, in which an algorithm can access polynomially many bits of an input (Remark 3.2).
- The paper leaves open whether the conjecture holds under the modified noise operator that adds noise to every coordinate (Remark 3.3).

> [!notation]
> - $N$ — the number of coordinates of the observation.
> - $\mu$ — the planted distribution on the observation.
> - $\nu$ — the null distribution on the observation.
> - $T_\delta$ — the resampling noise operator: each coordinate is kept with probability $1-\delta$ and redrawn from $\nu$ with probability $\delta$.
> - $\delta$ — the resampling probability of $T_\delta$.
