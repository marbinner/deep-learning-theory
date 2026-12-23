---
type: paper
title: "Ratios of Norms for Polynomials and Connected n-width Problems"
authors: [Vasily A. Prokhorov, Edward B. Saff, Maxim Yattselev]
year: 2009
venue: "Complex Analysis and Operator Theory 3, 501–524"
arxiv: "0804.3748"
doi: "10.1007/s11785-008-0095-5"
summary: "Computes how fast the best approximation of bounded polynomials by linear spaces improves with the dimension of the space, and quotes the classical results of Widom and of Fisher and Micchelli for all bounded analytic functions."
review: draft
---

## What it shows

Take a bounded region of the complex plane without holes, and a compact set inside it. The functions that are analytic in the region and at most one in absolute value there are very smooth on the set. So a linear space of low dimension approximates all of them well on the set. The Kolmogorov width measures how well the best space of a given dimension does.

The introduction (Section 1) quotes two classical results. In both, the region $G$ is bounded and simply connected, and the set $E\subset G$ is compact, regular in the sense of potential theory, and has a connected complement. The error is the largest absolute value on $E$.

- **The rate, quoted from Widom (1972).** As the dimension grows, the width falls like a geometric sequence whose rate is the inverse of a capacity (Eq. 1.1):

$$\lim_{k\to\infty}\frac1k\log\delta_k=-\frac1C.$$

- **The exact value, quoted from Fisher and Micchelli (1980).** The width is the solution of a problem about zeros (Eq. 1.2). Choose $k$ points $z_1,\dots,z_k$, and look for the function in the class that vanishes at all of them and is as large as possible on $E$. The width is the smallest value that this maximum takes over all choices of the points:

$$\delta_k=\inf_{z_1,\dots,z_k}\ \sup\bigl\{\max_{z\in E}|h(z)|:\ h\in U,\ h(z_1)=\dots=h(z_k)=0\bigr\}.$$

The authors add that it is enough to let $h$ run over Blaschke products.

The paper's own results are about polynomials.

- The class now has only the polynomials of degree at most $q$ that are bounded by one on $G$. If the dimension $k$ and the degree $q$ grow with $k/q\to0$, the rate is $-1/C$, as for all bounded analytic functions (Eq. 3.15). If $k/q$ tends to a positive limit, the rate comes from a minimal energy problem of potential theory (Theorem 3.3).
- The same limits hold for an extremal problem about products of two polynomials, which compares their largest value on $E$ with that on the boundary of $G$ (Theorems 3.1 and 3.2).

> [!notation]
> - $G$ — the region in which the functions are analytic.
> - $E$ — the compact set inside $G$ on which they are approximated.
> - $U$ — the class of analytic functions on $G$ with absolute value at most one.
> - $h$ — a function in $U$.
> - $z$ — a point of the complex plane. The points $z_1,\dots,z_k$ are zeros of $h$.
> - $\delta_k$ — the Kolmogorov width of $U$ on $E$: the largest distance of a function in $U$ from a linear space of dimension $k$, for the best such space.
> - $C$ — the capacity of the condenser formed by $E$ and the boundary of $G$, also called the Green capacity of $E$ in $G$. Put a unit charge on $E$ and the opposite charge on the boundary, both in equilibrium. Then $1/C$ is the difference between the values of the logarithmic potential on $E$ and on the boundary (proof of Theorem 3.2).
> - $q$ — the largest degree of the polynomials.

## Limits

- The paper quotes Eqs. (1.1) and (1.2) and does not prove them. The sources are H. Widom, "Rational approximation and n-dimensional diameter", Journal of Approximation Theory 5 (1972), 343–361, and S. D. Fisher and C. A. Micchelli, "The n-width of analytic functions", Duke Mathematical Journal 47 (1980), 789–801. They were not read for this note.
- Eq. (1.1) is a limit. It gives no constant and no bound at a fixed dimension.
- The functions have one complex value. The paper has no statement for functions with values in a space of many dimensions.
- The region is bounded, so a strip or a half plane is not covered as it stands. A conformal map carries the two quoted results over, since bounded analytic functions stay bounded and analytic under it. The paper does not say this.
- Nothing in the paper is about training or differential equations.

This note describes the arXiv version of April 2008, which is the only one. The published paper was not compared with it.
