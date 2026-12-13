---
type: paper
title: "On Single Index Models beyond Gaussian Data"
authors: ["Joan Bruna", "Loucas Pillaud-Vivien", "Aaron Zweig"]
year: 2023
venue: arXiv preprint
arxiv: "2307.15804"
summary: Studies SGD on single-index models beyond Gaussian data, with a multivariate Stein bound on the error of the Gaussian comparison and a heuristic argument for product measures that rests on a conjecture that the iterates remain incoherent.
review: draft
---

## What it shows

> [!notation]
> - $s$ — the information exponent of the link function, the order of its first non-zero Hermite coefficient; the source writes it `s`.

- Explores the picture of [[Single-index models]] beyond Gaussian inputs, where the stability and spherical symmetry of the Gaussian are violated, building on the framework of online SGD of [[benarous2021online]] and focusing on the planted setting in which the link is known (Abstract).
- Its main results establish that SGD can efficiently recover the unknown direction of a single-index model in the high-dimensional regime, under assumptions that extend previous works (Yehudai and Shamir 2020; Wu 2022) (Abstract).
- For SGD under product measures it outlines a heuristic argument, which rests on a conjecture that the iterates remain incoherent (Conjecture 4.18); [[young2026when]] proves this conjectured bound for the spherical update over the time scale that learning requires.
- Its multivariate Stein bound controls the error of the Gaussian comparison by the sum of the squared $\ell_4$ norms of the two directions (its Proposition 4.16); it also treats information exponents $s \le 2$ in quasi-symmetric settings ([[young2026when]], Section 2).

## Limits

- The argument for product measures is heuristic and rests on Conjecture 4.18, which the paper states and does not prove ([[young2026when]], Section 2).
- The paper does not analyze information exponents above two, and does not cover the spherical update that [[young2026when]] treats ([[young2026when]], Section 2).