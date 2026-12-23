---
type: paper
title: "New solution of a problem of Kolmogorov on width asymptotics in holomorphic function spaces"
authors: [Oscar F. Bandtlow, Stéphanie Nivoche]
year: 2021
venue: "Journal of the European Mathematical Society 24, 2493–2532"
arxiv: "1906.00918"
doi: "10.4171/JEMS/1148"
summary: "Computes how fast the best approximation of bounded analytic functions of several complex variables by linear spaces improves with the dimension, and quotes the classical formula for their entropy in one variable."
review: draft
---

## What it shows

Take the functions that are analytic in a domain and at most one in absolute value there, and look at them on a compact set inside the domain. Two numbers say how small this class is. The Kolmogorov width measures how well the best linear space of a given dimension approximates all of the class. The entropy is the logarithm of the number of small sets that are needed to cover it. In both, the error is the largest absolute value on the compact set.

- **One variable, quoted (Section 1.1).** As the accuracy $\varepsilon$ tends to zero,

$$\lim_{\varepsilon\to0}\frac{h(\varepsilon)}{(\log(1/\varepsilon))^2}=\frac{C}{2\pi}.$$

The paper credits this to Erokhin (1958), Babenko (1958), Levin and Tikhomirov (1968) and Widom (1972). The assumptions are that the boundary of $G$ has positive logarithmic capacity and that the complement of $G$ has countably many connected components. The capacity $C$ is defined for a domain and a compact set for which the Dirichlet problem between them can be solved.

- **Entropy and widths carry the same information (Section 1.2).** The limit for the entropy exists if and only if the limit for the widths exists. The paper refers to Zakharyuta for the proof.
- **The main result (Theorem 1.1).** Let $G$ be a domain in the space of $q$ complex variables that is strictly hyperconvex, and let $E$ be a compact subset that is not pluripolar. Then

$$\lim_{k\to\infty}\frac{-\log\delta_k}{k^{1/q}}=2\pi\Bigl(\frac{q!}{C}\Bigr)^{1/q}.$$

For one variable the right side is $2\pi/C$, so the widths fall like a geometric sequence. The theorem has two halves. The widths are not smaller than this under the assumptions above. They are not larger if $G$ is bounded and hyperconvex. The formula was known before, for sets $E$ that are regular and have positive volume. The new proof does not go through Zakharyuta's conjecture.

> [!notation]
> - $G$ — the domain in which the functions are analytic, `D` in the paper.
> - $E$ — the compact set inside $G$ on which they are approximated, `K` in the paper.
> - $q$ — the number of complex variables.
> - $\varepsilon$ — the accuracy of a covering.
> - $h(\varepsilon)$ — the entropy: the natural logarithm of the smallest number of sets of diameter at most $2\varepsilon$ that cover the class.
> - $\delta_k$ — the Kolmogorov width: the largest distance of a function in the class from a linear space of dimension less than $k$, for the best such space.
> - $C$ — the capacity of $E$ relative to $G$. In one variable, take the harmonic function between $E$ and the boundary of $G$ that is $-1$ on $E$ and $0$ on the boundary. Then $C$ is its flux through a curve around $E$. In several variables it is defined with the Monge–Ampère operator.

A domain is hyperconvex if it has a continuous plurisubharmonic function with negative values that tends to zero at the boundary. It is strictly hyperconvex if such a function extends a little beyond the boundary. In one variable, hyperconvex means that the Dirichlet problem can be solved.

## Limits

- The one-variable formula is quoted without a proof. The four sources named above were not read for this note.
- Section 1.1 states the one-variable formula for the entropy only. The formula for the widths in one variable follows from the equivalence in Section 1.2, or from Theorem 1.1 with one variable.
- All results are limits. They give no constant and no bound at a fixed dimension or accuracy.
- The functions have one complex value. The paper has no statement for functions with values in a space of many dimensions.
- The capacity here is $2\pi$ times the one in [[prokhorov2009ratios]], which is defined with unit charges. With this factor the two formulas for the widths in one variable are the same.
- Nothing in the paper is about training or differential equations.

Read for this note: the second arXiv version, of May 2020, Section 1. The proofs in Sections 2 and 3 were not checked, and the published paper was not compared.
