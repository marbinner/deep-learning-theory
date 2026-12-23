---
type: paper
title: "Extensive Properties of the Complex Ginzburg-Landau Equation"
authors: [Pierre Collet, Jean-Pierre Eckmann]
year: 1999
venue: "Communications in Mathematical Physics 200, 699–722"
arxiv: "chao-dyn/9802006"
doi: "10.1007/s002200050546"
summary: "Bounds the entropy per unit length of the long-time states of a nonlinear wave equation from both sides, and quotes Kolmogorov and Tikhomirov's formula for bounded analytic functions in a strip."
review: draft
---

## What it shows

How many functions are there in a class, if two functions count as the same when they differ by less than a given accuracy? On a long interval this number grows exponentially with the length. The paper studies the rate of this growth, the entropy per unit length. The limit of a long interval is taken first, and the accuracy goes to zero afterwards (Section 4).

**A quoted formula (Theorem 4.1).** The paper takes three formulas from Kolmogorov and Tikhomirov, for classes of functions on the real line that extend to analytic functions of a complex variable $z$. As $\varepsilon$ tends to zero, the ratio of the two sides tends to one.

- For the analytic functions in the strip $|\operatorname{Im}z|<r$ with absolute value less than $c$:

$$h(\varepsilon)\sim\frac{1}{\pi r}\Bigl(\log\frac1\varepsilon\Bigr)^2.$$

- For the functions that are analytic in the whole plane with absolute value at most $c\exp(\kappa|\operatorname{Im}z|)$:

$$h(\varepsilon)\sim\frac{2\kappa}{\pi}\log\frac1\varepsilon.$$

- For functions in the whole plane that may grow faster, like $\exp(\kappa|\operatorname{Im}z|^\beta)$ with $\beta>1$, the power of the logarithm is $2-1/\beta$, between the other two.

The bound $c$ does not appear in the leading term.

**The paper's own results** are about the complex Ginzburg–Landau equation on the whole line or plane. Its long-time states form a set of bounded functions that are analytic in a strip.

- The entropy per unit length of this set is at most a constant times $\log(1/\varepsilon)$ (Theorem 4.2). So the set is much smaller than the class of all bounded analytic functions in the strip.
- For small $\varepsilon$ it is also at least a positive constant times $\log(1/\varepsilon)$ (Theorem 7.1).
- On an interval of fixed length the same set needs more than any power of $1/\varepsilon$ many balls, so its dimension there is infinite (Lemma 3.2).

> [!notation]
> - $\varepsilon$ — the accuracy: the radius of the balls that cover the class, in the largest absolute value on the interval.
> - $h(\varepsilon)$ — the entropy per unit length: the logarithm of the smallest number of balls that cover the class on an interval, divided by the length of the interval, in the limit of infinite length.
> - $z$ — a complex variable.
> - $\operatorname{Im}$ — the imaginary part of a complex number.
> - $r$ — half the width of the strip, `h` in the paper.
> - $c$ — the bound on the functions, `C` in the paper.
> - $\kappa$ — the rate at which the functions may grow away from the real line, `σ` in the paper.
> - $\beta$ — the power in the growth, `p` in the paper.

## Limits

- Theorem 4.1 is quoted without a proof. The source is A. N. Kolmogorov and V. M. Tikhomirov, "ε-entropy and ε-capacity of sets in functional spaces", in the third volume of Kolmogorov's selected works (1993). It was not read for this note.
- The formula holds in the limit of an infinite interval and then of small $\varepsilon$. It gives no bound on an interval of fixed length.
- The functions have one value at each point. There is no statement for functions with values in a space of many dimensions.
- The formula counts functions. The paper does not turn it into the dimension of an approximating linear space.
- The remark after Theorem 4.2 prints the formula for the strip again with a further factor $1/\log_2\mathrm{e}$. The two agree if the logarithms are natural in the theorem and have base two in the remark. The paper does not say which base it uses.
- Nothing in the paper is about training or neural networks.

Read for this note: the arXiv version of February 1998, Sections 1 to 5 and the statements in Sections 6 and 7. The proofs of the two bounds were not checked, and the published paper was not compared.
