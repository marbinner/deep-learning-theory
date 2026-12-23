---
type: paper
title: "A universal compression theory for lottery ticket hypothesis and neural scaling laws"
authors: [Hong-Yi Wang, Di Luo, Tomaso Poggio, Isaac Chuang, Liu Ziyin]
year: 2026
venue: "International Conference on Learning Representations (ICLR 2026)"
arxiv: "2510.00504"
summary: "Compresses the units of a wide layer to polylogarithmically many weighted units by matching moments, so that the prediction after training changes by a vanishing amount if it is analytic in the start."
review: draft
---

## What it shows

- **Theorem 5** (dynamical lottery ticket hypothesis). The trained parameters are $m$ vectors $w_i$ of a fixed dimension $q$, with norms below a constant. The scalar prediction does not change when the vectors are permuted, and the training map commutes with permutations. The prediction after training, as a function of the start, satisfies Assumption 1. Then every start has a compressed start of $O\bigl(\log^{q}(m/\varepsilon(m))\bigr)$ weighted units for which the prediction after training differs from that of the wide network by $\varepsilon(m)$. The compressed start "does not depend on" the prediction function or the training map.
- **Assumption 1**: the function has the form $h\bigl(\sum_i g(w_i)\bigr)$, where $g$ and $h$ do not depend on the width and have Taylor series with finite radii of convergence.
- **The kept units** are units of the wide start with their vectors unchanged. Unit $j$ gets a weight $c_j\ge0$, and the weights are chosen so that the moments up to an order $k$ agree: $\sum_i w_i^{\otimes r}=\sum_j c_j w_j^{\otimes r}$ for $r=0,\dots,k$ (Eq. 90). A linear dependence among the moments of more than $\binom{q+k}{k}$ units removes one of them (Theorem 2, Algorithm 2).
- **The training of the kept units** (Section 5, Appendix C). The weights $c_j$ stay fixed, and the output is $\sum_j c_j g(w_j,x)$. The update rule is the old one, except that each gradient with respect to $w_j$ is multiplied by $c_j^{-1}$. Both networks take the same mini-batches. For Adam this factor cancels if the small constant in the denominator is neglected.
- For a two-layer network, $c_j$ can be moved into the output weight, which gives a standard network with the same output (Eq. 15).
- Figure 4 trains a network of width $10^4$ and its compression to width $10^3$ with SGD, Rprop and AdamW on a function of two variables, and the loss curves nearly coincide.

## Limits

- The agreement in Theorem 5 is up to $\varepsilon(m)$, which vanishes with the width. It is not equality at a given width, although the text of Section 5 calls the two dynamics identical.
- Assumption 1 is a condition on the prediction after training. The authors write that it is "theoretically not clear" whether it holds even if the prediction itself satisfies it. They expect it when each step is analytic and the number of steps is finite compared to the width.
- **Deep networks are open.** The authors expect that each layer can be compressed to a vanishing portion of its width, "but the scaling of `d'` is an open question", where `d'` is the compressed width.
- The error decays slowly when the dimension $q$ of a unit is large (Section 7).
- What is said here was read in version 2 on arXiv, of March 2026: Sections 2 and 4 to 7 and Appendices A, C and D.

> [!notation]
> - $q$ — the dimension of the vector of one unit; the paper writes `m`, and `d` for the width.
> - $\varepsilon(m)$ — the error allowed at width $m$, a function that vanishes as the width grows.
> - $g$, $h$ — the function of one unit, and the function of the sum over the units.
> - $c_j$ — the weight of the kept unit $j$.
> - $r$ — the order of a moment.
