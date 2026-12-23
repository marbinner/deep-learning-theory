---
type: paper
title: "Chebyshev approximation and the global geometry of sloppy models"
authors: [Katherine N. Quinn, Heather Wilber, Alex Townsend, James P. Sethna]
year: 2019
venue: Physical Review Letters 122, 158302, under the title "Chebyshev Approximation and the Global Geometry of Model Predictions"
arxiv: "1809.08280"
doi: "10.1103/PhysRevLett.122.158302"
summary: "Shows that the predictions of a model at many times lie in an ellipsoid whose axes shrink geometrically, if each prediction is an analytic function of time, at a rate set by the size of the region where it is analytic."
review: draft
---

## What it shows

A model with parameters $\theta$ predicts a number $f(x;\theta)$ under a condition $x$ of an experiment, for instance the time of a measurement. The condition is scaled to $-1\le x\le1$. For one $\theta$, the predictions at $N$ fixed conditions form a vector in $\mathbb{R}^N$. The paper asks for the shape of the set of all these vectors. In many models with many parameters this set is long in a few directions and very thin in the others, and the paper derives this from the smoothness of $f$ in $x$.

- Suppose that for every $\theta$ the function $x\mapsto f(x;\theta)$ extends to an analytic function inside the Bernstein ellipse with parameter $\rho>1$, with absolute value at most $M$ there. Then all the vectors lie in one ellipsoid, and its width number $k$ is at most

$$\frac{2M\sqrt{4N^2-3N}\,\rho^{-k+2}}{\sqrt{\rho^2-1}}+\frac{4M\rho^{-N+1}}{\rho-1},\qquad 2\le k\le N\qquad\text{(Eq. 8)}.$$

- The proof replaces $f$ by its Chebyshev series, cut off after $N$ terms. The error and the coefficients are bounded by a known theorem (Theorem 1, quoted from a book of Trefethen).
- A new theorem on matrices gives the widths. Let $A$ be a symmetric positive definite matrix, and let $E$ be the diagonal matrix with entries $1,a,a^2,\dots$ for some $0<a<1$. Then eigenvalue number $k+1$ of $EAE$ is at most $a^{2k}/(1-a^2)$ times the largest absolute entry of $A$ (Theorem 2). This proves an earlier conjecture.
- A similar bound holds if the derivatives of $f$ in $x$ are bounded in a suitable way (Eqs. 9 to 11). The widths computed for a sum of exponentials, a chemical reaction rate and an epidemic model stay below the bound and shrink at a similar rate (Fig. 1).
- With two conditions, such as time and temperature, the widths still shrink, but more slowly than geometrically (Eq. 15). If $f$ has only finitely many derivatives in $x$, the bound falls like a power (Supplement, Section I).

> [!notation]
> - $N$ — the number of conditions at which the model is evaluated.
> - $\rho$ — the parameter of the Bernstein ellipse. This is the ellipse in the complex plane with foci $-1$ and $1$ whose two half axes add up to $\rho$.
> - $M$ — a bound on the absolute value of the predictions inside the ellipse, for all parameters.
> - $A$ — a symmetric positive definite matrix.
> - $E$ — a diagonal matrix whose entries are powers of $a$.
> - $a$ — a number between zero and one.

## Limits

- The variable in which $f$ is analytic is the condition of the experiment, and the parameters are fixed along each function. The paper does not treat training, gradient descent or a path of parameters.
- The region is a Bernstein ellipse around an interval. The paper has no bound for a region of another shape, other than through an ellipse inside it.
- The bound grows with the number $N$ of conditions through its constant.
- The bounds are upper bounds. They do not show that the set is as wide as the ellipsoid.
- The preprint is not consistent about a constant. The text before Theorem 2 gives a radius four times as large as the one that Eq. (5) implies and Eq. (8) uses.

This note describes the arXiv version, which has the title above. The published letter has another title, "Chebyshev Approximation and the Global Geometry of Model Predictions", and was not compared with it.
