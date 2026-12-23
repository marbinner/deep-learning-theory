---
type: paper
title: "Some inverse spectral results for semi-classical Schrödinger operators"
authors: [Victor Guillemin, Alejandro Uribe]
year: 2007
venue: "Mathematical Research Letters 14(4), 623-632"
arxiv: "math/0509290"
doi: "10.4310/MRL.2007.v14.n4.a7"
summary: "Shows that the low energy levels of a quantum particle in a well with mirror symmetry, known for all small values of Planck's constant, determine every derivative of the potential at the bottom of the well."
review: draft
---

## What it shows

The Schrödinger operator $-\hbar^2\Delta+V$ gives the energy levels of a quantum particle in a potential $V$. The question is whether the low levels, known for all small values of $\hbar$, determine $V$. The potential is smooth and has a single lowest point, at the origin.

- Let $V$ stay the same when the sign of any coordinate changes, and let it begin as $\sum_ju_j^2x_j^2$ near the origin, with positive numbers $u_j$ that are linearly independent over the rational numbers. Then the levels in a small interval above the minimum, for all $\hbar$ below some bound, determine the whole Taylor series of $V$ at the origin. If $V$ is real-analytic, they determine $V$ (Theorem 1.1).
- The proof has two steps. The levels determine the Birkhoff normal form of the classical motion near the bottom, a standard form that shows how the frequencies of the oscillations depend on their size (Theorem 1.2, quoted from a paper of the authors with Paul). This form determines the Taylor series of $V$, one order after the other (Theorem 1.3, which the authors call their main contribution).
- For a given number of terms of the Taylor series, the levels below some power of $\hbar$ are enough (Theorem 1.4).
- The same holds on a curved space whose metric is known and has the same mirror symmetries near the lowest point (Theorem 3.1).

> [!notation]
> - $V$ — the potential, a function on space with the value zero at its lowest point.
> - $\hbar$ — Planck's constant, treated as a small number that can vary.
> - $\Delta$ — the Laplace operator, the sum of the second derivatives.
> - $u_j$ — the square root of the coefficient of $x_j^2$ in the potential. It is proportional to the frequency of small oscillations along the axis $j$.

## Limits

The data are the levels for every small $\hbar$ and not the levels of one operator. The proof uses the mirror symmetry to write the potential as a function of the squares of the coordinates, and the paper says nothing about potentials without it. If the $u_j$ are not independent over the rational numbers, the authors state that the terms up to the first place where such a relation matters can still be recovered, and refer to the other paper for it. The paper does not treat levels that are known with an error. It also does not mention that the order of the axes cannot be recovered: exchanging two axes gives another potential with the same levels.

The preprint differs from the published paper, which is the one described here. Its abstract leaves out the symmetry, its Theorem 1.1 has $u_j$ where the published one has $u_j^2$, and its Theorem 1.2 is the published Theorem 1.3.
