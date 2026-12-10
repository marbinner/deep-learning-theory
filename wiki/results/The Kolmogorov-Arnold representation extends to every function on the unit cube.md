---
type: result
summary: Every function on the unit cube, continuous or not, is exactly a sum of 2d+1 values of one univariate function at sums of universal continuous inner functions, and the outer function has the continuity of the target.
rigor: proved
kind: theorem
provenance: published
source: "[[ismailov2026addressing]]"
locator: "Theorem 1"
assumes: ["[[Input dimension at least two]]"]
uses: ["[[Kolmogorov-Arnold representation (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm]
shows: ["[[Exact representation by univariate functions]]"]
about: ["[[Kolmogorov-Arnold representation]]"]
review: draft
---

Let $d \geq 2$ and let $f : [0,1]^d \to \mathbb{R}$ be any function, continuous or not. Then there are universal continuous univariate functions $\psi_{q,j} : \mathbb{R} \to \mathbb{R}$, for $q = 1, \dots, 2d+1$ and $j = 1, \dots, d$, independent of $f$, and a univariate function $\Phi$ depending on $f$, such that

$$f(x) = \sum_{q=1}^{2d+1} \Phi\Bigl(\sum_{j=1}^{d} \psi_{q,j}(x_j)\Bigr)$$

for every $x = (x_1, \dots, x_d) \in [0,1]^d$. If $f$ is continuous then $\Phi$ can be chosen continuous; if $f$ is discontinuous and bounded then $\Phi$ is discontinuous and bounded; if $f$ is unbounded then $\Phi$ is unbounded.

> [!notation]
> - $\Phi$ — the single outer univariate function, which depends on the target and has the continuity of the target.

## Proof

The source states the result as Theorem 1 and attributes it to its reference [17]; it gives no proof here. Remark 1 explains why the result does not follow from the classical theorem: the classical theorem guarantees the representation for continuous functions, and a discontinuous function on the cube is not one of them, so the extension needs a separate proof (Remark 1, the paragraph before Theorem 1).

## Remarks

- There is no `quote` block. The arXiv rendering of [[ismailov2026addressing]] follows every displayed formula with an empty math element, so the word stream that `dlt verify` reads is broken around the statement and no passage of Remark 1 can be compared automatically. The passage is Theorem 1 and the paragraph that introduces it; it was compared by hand with the text of arXiv:2408.16389 (version of 2025-12-05).
- The source numbers the input dimension by `n`; this note writes $d$, which is the wiki's symbol for the input dimension, so the $d(2d+1)$ inner functions of the classical theorem keep their count.
- The target is unrestricted: the representation covers every function on the cube, not only the continuous ones. The price is a single outer function $\Phi$, which is as irregular as the target.
- [[Kolmogorov-Arnold representation theorem|Kolmogorov's theorem]] is the case of a continuous target, with the outer functions allowed to differ from term to term; this result gives one outer function for every target.
- The result is stated on the unit cube. The paper's Corollary 1 carries it to any bounded domain: it applies Theorem 1 to any extension of the function to a closed cube, which need not be continuous, and the paper says that this does not follow from the classical theorem (the paragraph before Corollary 1).
