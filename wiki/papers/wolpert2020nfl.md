---
type: paper
title: "What is important about the No Free Lunch theorems?"
authors: ["David H. Wolpert"]
year: 2021
venue: "Black Box Optimization, Machine Learning, and No-Free Lunch Theorems, Springer Optimization and Its Applications, Springer, pp. 373--388"
arxiv: "2007.10928"
doi: 10.1007/978-3-030-66515-9_13
summary: "A chapter on what the No Free Lunch theorems do and do not say: the inner product formula that determines an algorithm's performance, the exchange of advantage between problem sets, and consequences for cross-validation."
review: draft
---

## What it shows

- States the inner product formula for search: the performance distribution of any algorithm is an inner product between a vector that holds everything about how the algorithm operates and the distribution over objective functions, so how well an algorithm performs is determined by how well it is aligned with that distribution (Section 2 and Appendix A.1).
- States the core identity of the NFL theorem for search: the sum over all objective functions $f$ of the expected performance of an algorithm does not depend on the algorithm, and for any subset of the objective functions the expected performance inside it determines the expected performance outside it (Appendix A.1, eq. (9)).
- Proves the NFL theorem for when the distributions over problems vary: if one algorithm performs better than another over a set of distributions, it must perform correspondingly worse over the remaining ones (Appendix A.2).
- Derives the consequence for cross-validation: cross-validation and anti-cross-validation are two learning algorithms, and by the NFL theorems for supervised learning there is no a priori basis for preferring either; anti-cross-validation beats cross-validation as often as the reverse, over the set of all target functions weighted by performance (Section 4).
- Discusses how the theorems reconcile with lower bounds on generalization error that assume no distribution over problems, and with claims of a Bayesian Occam's razor and of an algorithmic-information-theory refutation of NFL (Section 5).

## Limits

- The supervised learning theorems are stated for symmetric loss functions and additional conditions on it, with the details referred to an earlier paper of the author that the chapter does not reproduce (Section 4 and Appendix A.3).
- The chapter is expository: it restates and discusses results proved elsewhere, and the experiments it reports on translated search techniques are its own, without formal justification (Sections 6 and 7).
