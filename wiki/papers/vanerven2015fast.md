---
type: paper
title: "Fast rates in statistical and online learning"
authors: [Tim van Erven, Peter D. Grünwald, Nishant A. Mehta, Mark D. Reid, Robert C. Williamson]
year: 2015
venue: "Journal of Machine Learning Research, 16(54):1793--1861"
arxiv: "1507.02592"
summary: "A survey unifying conditions that give fast O(1/n) excess-risk rates in statistical and online learning, centred on the central condition and stochastic mixability."
review: draft
---

## What it shows

- Defines the rate of a learning algorithm as the worst-case expected excess risk over a class of distributions, and calls a decision problem with a finite hypothesis class one that allows for fast rates when some algorithm achieves rate $O(1/n)$ (Section 2.1, Eq. (2)).
- Introduces the strong `\eta`-central condition, a one-sided exponential moment condition on the excess loss, and the `v`-central condition that weakens it to allow intermediate rates (Definition 3.4, Definition 5.40).
- Shows that, for bounded losses, the `v`-central condition is equivalent to the generalized Bernstein condition with `u(x) \asymp x/v(x)`, which includes the standard `(\beta,B)`-Bernstein condition when `v(x) \asymp x^{1-\beta}` and, in well-specified classification, corresponds to the Tsybakov margin condition (Theorem 5.41, Examples 2.3 and 5.42).
- Proves that the strong central condition gives empirical risk minimization an exact oracle inequality with an excess-risk bound of order `(log(1/delta) + log N)/n` on a finite class of size `N` (Theorem 7.56), extends it to VC-type classes (Theorem 7.57), and derives intermediate rates under the `v`-central condition (Corollary 7.58).

## Limits

- The fast-rate theorem for the central condition is proved only for bounded losses; for unbounded losses the central and Bernstein conditions are not equivalent in either direction (Examples 5.44 and 5.45, Section 5.2).
- The equivalence of the central condition, stochastic mixability and their variants is established only under additional assumptions such as bounded loss, convexity, or specific forms of the distribution class; for unbounded losses several equivalences remain open (Section 8).
- When the hypothesis class is not convex, ERM cannot attain a uniform fast bound, and whether any algorithm can is not known in general; the non-uniform bounds obtainable there depend on the relation between loss, class and distribution, while the central-condition bounds are relatively uniform over the distributions in the class (Section 1).
- The paper focuses on equivalence of fast-rate conditions, not on showing that fast rates can always be obtained under them, and it leaves as open characterizing when the resulting rates are minimax optimal and which proper algorithms attain them (Section 8).
