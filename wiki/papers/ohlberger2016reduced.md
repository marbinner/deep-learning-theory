---
type: paper
title: "Reduced Basis Methods: Success, Limitations and Future Challenges"
authors: [Mario Ohlberger, Stephan Rave]
year: 2016
venue: "Proceedings of ALGORITMY 2016, 1–12"
arxiv: "1511.02021"
summary: "A survey of methods that replace a large differential equation by a small linear space of solutions, with a simple example, a jump that moves, for which every such space needs a very large dimension."
review: draft
---

## What it shows

Reduced basis methods solve a differential equation inside a linear space of few dimensions that is chosen in advance. They work when some such space is close to all solutions of interest. The Kolmogorov width says how close the best space of a given dimension comes. The dimension is written $k$ here and `N` in the paper.

- **When it works.** For linear coercive problems, such as many elliptic equations, whose dependence on the parameters is a sum of $q$ products, the widths fall at least like $\exp(-c\,k^{1/q})$ (Theorem 3.1).
- **When it fails (Section 5.1).** Let a jump move with speed one across the unit interval, starting from the left end. At time $\tau$ the solution is one to the left of the point $\tau$ and zero to the right of it. For the set of these functions, for all times between zero and one, the paper finds that the width is at least of the order

$$\delta_k\gtrsim k^{-1/2}.$$

Here the distance is the one of square integrable functions on the interval. So even the path of a single solution is not close to a linear space of few dimensions.

- **The reason.** Cut the interval into $2k$ equal pieces. The functions that are one on a piece and zero elsewhere are orthogonal and have the norm $(2k)^{-1/2}$. No space of dimension $k$ is close to all of them.
- **Speed as the parameter.** If the speed of the jump varies as well and one solution is a function of space and time, the paper states the same order $k^{-1/2}$, without writing out the argument.

> [!notation]
> - $\delta_k$ — the Kolmogorov width: the largest distance of a solution in the set from a linear space of dimension at most $k$, for the best such space.
> - $\tau$ — the time in the equation, and also the place of the jump.
> - $q$ — the number of terms in the sum by which the equation depends on its parameters.
> - $c$ — a positive constant.
> - $z$ — a point of the unit interval.

## Limits

- **The constant in the paper is not right.** The paper states the bound with the factor one half. Its proof says that the set contains the functions that are one on a short piece. It does not. It contains the functions that are one from the left end up to a point, and the short ones are differences of two of these. With this repaired, the argument gives $\tfrac14k^{-1/2}$. The factor one half fails for $k=1$: every function in the set is within $\sqrt{1-8/\pi^2}\approx0.44$ of the line spanned by $\cos(\pi z/2)$. The order $k^{-1/2}$ is not affected. This remark was worked out for this note and is not in the paper.
- The example has a jump, so it says nothing about smooth solutions.
- The example is a transport equation. The paper does not treat neural networks or training.

Read for this note: the second arXiv version, of January 2016, Sections 1, 2, 5.1 and the statement of Theorem 3.1. The proof of Theorem 3.1 was not checked, and the version in the proceedings was not compared.
