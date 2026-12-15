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
independent-of: [data, initialization, objective, algorithm]
shows: ["[[Exact representation by univariate functions]]"]
about: ["[[Kolmogorov-Arnold representation]]"]
review: draft
---

Let $d \geq 2$ and let $f : [0,1]^d \to \mathbb{R}$ be any function, continuous or not. Then there are universal continuous univariate functions $\psi_{q,j} : \mathbb{R} \to \mathbb{R}$, for $q = 1, \dots, 2d+1$ and $j = 1, \dots, d$, independent of $f$, and a univariate function $\Phi$ depending on $f$, such that

$$f(x) = \sum_{q=1}^{2d+1} \Phi\Bigl(\sum_{j=1}^{d} \psi_{q,j}(x_j)\Bigr)$$

for every $x = (x_1, \dots, x_d) \in [0,1]^d$. If $f$ is continuous then $\Phi$ can be chosen continuous; if $f$ is discontinuous and bounded then $\Phi$ is discontinuous and bounded; if $f$ is unbounded then $\Phi$ is unbounded.

> [!notation]
> - $\Phi$ — the single outer univariate function, which depends on the target and has the continuity of the target.

```quote
It states that for the unit cube $\mathbb{I}^{n},~\mathbb{I}=[0,1],~n\geq 2,$ there exist $n(2n+1)$ universal, continuous, one-variable functions $\varphi_{q,p}(x_{p}),$ $q=1,...,2n+1,$ $p=1,...,n,$ such that each function $f\in C(\mathbb{I}^{n})$ admits the precise representation [...] where $\Phi$ is a one-variable function depending on $f$. If $f$ is continuous, then $\Phi$ can be chosen to be continuous as well, if $f$ is discontinuous and bounded, then $\Phi$ is also discontinuous and bounded. If $f$ is unbounded, then $\Phi$ is also unbounded.
```

## Proof

The source states the result as Theorem 1 and attributes it to its reference [17]; it gives no proof here. Remark 1 says the result does not follow from the original KART — the original KART guarantees the representation for continuous functions, and a discontinuous function on the cube is not one of them — and cites [15] for a proof of the extension (Remark 1, the paragraphs before Theorem 1).

## Remarks

- The quote above keeps the two passages of Remark 1 and Theorem 1 that the word stream of `dlt source ismailov2026addressing` carries: the sentence that states the representation, with its condition $n\geq 2$, and the sentence on the outer function $\Phi$ and its continuity. The body of Theorem 1 between them — its statement of the form of the representation and the display — lies in a passage the stream drops, because arXiv's rendering follows every displayed formula with an empty math element that leaves the stream inside a formula from the first display onwards; that body was compared by hand with the text of arXiv:2408.16389 (version of 2025-12-04).
- The source numbers the input dimension by `n`; this note writes $d$, which is the wiki's symbol for the input dimension, so the $d(2d+1)$ inner functions of the classical theorem keep their count.
- The target is any function on the cube, continuous or not; when it is unbounded, $\Phi$ is unbounded too. The price of covering every function is a single outer function $\Phi$, which is as irregular as the target.
- [[Kolmogorov-Arnold representation theorem|Kolmogorov's theorem]] is the case of a continuous target, with the outer functions allowed to differ from term to term; this result gives one outer function for every target.
- The result is stated on the unit cube. The paper's Corollary 1 carries it to any bounded domain: it applies Theorem 1 to any extension of the function to a closed cube, which need not be continuous, and the paper says that this does not follow from the classical theorem (the paragraph before Corollary 1).
