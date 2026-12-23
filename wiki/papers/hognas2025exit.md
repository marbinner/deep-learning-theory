---
type: paper
title: "Exit times for some nonlinear autoregressive processes"
authors: [Göran Högnäs, Brita Jung]
year: 2025
venue: "Modern Stochastics: Theory and Applications 12(4), 375–392"
arxiv: "1912.08514"
doi: "10.15559/25-VMSTA277"
summary: "Upper bounds for the time in which a sequence that repeats a contracting map and adds small noise leaves an interval, from the least cost of a path of kicks, worked out for piecewise linear maps and for the square."
review: draft
---

## What it shows

The process starts at the origin, a fixed point of a continuous map of the line, and each step applies the map and adds independent noise of a small size.

- The least cost of a path out of $[-1,1]$, which for Gaussian noise is half the sum of the squared kicks, gives an upper bound on the exponent of the mean time of exit (Section 2, from a large deviation principle of [[klebaner1996large]]).
- For piecewise linear maps this least cost is computed (Section 3).
- For the map $f(x)=ax^2$ paths of two kicks give the bound $\frac12\bigl(\frac1a-\frac1{4a^2}\bigr)$ if $a\ge\frac12$ (Example 4.1). For smaller $a$ the best path of two kicks is a single kick.
- The Ricker model of a population is treated by numerical minimization.

> [!notation]
> - $a$ — the factor in front of the square.

## Limits

- The bounds are upper bounds on the time. No matching lower bound is proved for the nonlinear maps.
- For the square the authors note that more than two kicks can be better.

What is said here was read in the version on arXiv, of 2019.
