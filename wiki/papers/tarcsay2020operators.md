---
type: paper
title: "Operators on anti-dual pairs: self-adjoint extensions and the Strong Parrott Theorem"
authors: [Zsigmond Tarcsay, Tamás Titkos]
year: 2020
venue: "Canadian Mathematical Bulletin 63(4), 813–824"
arxiv: "2002.01718"
doi: "10.4153/S0008439520000065"
summary: "Extends symmetric operators to self-adjoint ones beyond Hilbert spaces, and derives when one contraction solves two linear operator equations at once."
review: draft
---

## What it shows

- **Corollary 3.2.** Let $\mathcal{U}$ and $\mathcal{W}$ be Hilbert spaces, and let $S_1$ and $S_2$ be continuous operators from one space into $\mathcal{U}$ and $\mathcal{W}$, and $T_1$ and $T_2$ continuous operators from $\mathcal{U}$ and $\mathcal{W}$ into another. With $\dagger$ for the adjoint, which the paper writes as a star, the following are equivalent:
  - $T_1S_1=T_2S_2$, $S_2^\dagger S_2\preceq S_1^\dagger S_1$ and $T_1T_1^\dagger\preceq T_2T_2^\dagger$;
  - there is an operator $C$ from $\mathcal{U}$ to $\mathcal{W}$ with $\lVert C\rVert\le1$, $CS_1=S_2$ and $T_2C=T_1$.
- The outer spaces need not be Hilbert spaces. They belong to anti-dual pairs, which are pairs of vector spaces with a form that is linear in one argument and antilinear in the other.
- The paper attributes the corollary to A. Yamada and gives a new proof of it. The proof defines $C$ on the range of $S_1$ and its adjoint on the range of $T_2^\dagger$, and extends the two with a generalized form of Parrott's theorem (Theorem 3.1).
- **Corollary 3.3** is the special case known as the strong Parrott theorem: there is a contraction with a given restriction to one subspace and a given projection onto another if and only if the two given maps, both contractions, agree where both are defined.

## Limits

- Corollary 3.2 states that $C$ exists. It gives no formula for it and does not say when it is unique.
- The paper is pure operator theory and has no application to networks.
- What is said here was read in version 2 on arXiv, of February 2020: Sections 1 to 3. The paper of Yamada was not read.

> [!notation]
> - $\mathcal{U}$, $\mathcal{W}$ — Hilbert spaces.
> - $S_1$, $S_2$, $T_1$, $T_2$ — the given operators.
> - $C$ — the operator that is looked for.
