---
type: definition
kind: property
summary: "The property of an estimation problem whose statistically sufficient sample size is polynomially smaller than the sample size needed by algorithms in a restricted class of computation."
source: "[[damian2024computational]]"
locator: "Section 1.1"
review: draft
---

A statistical estimation problem has a **computational-statistical gap** when the number of samples that suffice to estimate its parameter with no limit on computation is smaller, by a polynomial factor in the dimension, than the number of samples needed by every algorithm of a restricted class, such as [[Statistical query algorithm (definition)|statistical queries]] or low-degree polynomials, or by every polynomial-time algorithm under a conjecture. The gap is therefore always relative: it is a statement about a class of algorithms, or a statement conditional on a conjecture, and never a statement about all algorithms at once.

```quote
An important common theme across these different statistical models over recent years has been to understand computational-to-statistical gaps, namely comparing the required amount of samples needed to estimate $w^{\star}$, using either computationally efficient methods or brute-force search. Computational efficiency may be measured either by restricting estimation algorithms to belong to certain computational models, or by establishing reductions to problems believed to be computationally hard.
```

## Remarks

- The source states that its results give evidence of a computational-statistical gap of polynomial scale for a broad class of inference problems (Section 1.1), and that the gap is sharp for the single-index problem under the statistical-query and low-degree frameworks once the generative exponent exceeds two (Section 6).
- A gap that is proved for a restricted class of algorithms is not a statement that the problem is hard for every polynomial-time algorithm; the two are separated in the source, which treats the two routes as alternatives.
- The property belongs to a problem, not to an algorithm: results that establish one are about the problem's two sample complexities, and they name the class of algorithms in which the lower bound holds.
