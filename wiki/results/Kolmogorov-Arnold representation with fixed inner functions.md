---
type: result
summary: Every continuous function on the unit cube is exactly a sum of 2d+1 values of one continuous univariate function at fixed weighted sums of fixed nondecreasing inner functions, and only that outer function depends on the target.
rigor: proved
kind: theorem
provenance: published
source: "[[ismailov2026addressing]]"
locator: "The proof of Theorem 6, Remark 3"
assumes: ["[[Continuous target on a compact set]]", "[[Input dimension at least two]]"]
uses: ["[[Kolmogorov-Arnold representation (definition)]]"]
independent-of: [data, initialization, objective, algorithm]
shows: ["[[Exact representation by univariate functions]]"]
about: ["[[Kolmogorov-Arnold representation]]"]
review: draft
---

Let the target $f$ be [[Continuous target on a compact set|continuous on the compact set]] $[0,1]^d$ with $d \geq 2$. Then there are constants $a_j > 0$, for $j = 1, \dots, d$, with $\sum_{j=1}^{d} a_j = 1$, and nondecreasing continuous functions $h_q : [0,1] \to [0,1]$, for $q = 1, \dots, 2d+1$, both independent of $f$, and a continuous function $g$ on $[0,1]$ depending on $f$, such that

$$f(x) = \sum_{q=1}^{2d+1} g\Bigl(\sum_{j=1}^{d} a_j\, h_q(x_j)\Bigr)$$

for every $x = (x_1, \dots, x_d) \in [0,1]^d$.

> [!notation]
> - $a_j$ — the positive weight, summing to one, of coordinate $j$ in every term.
> - $h_q$ — the inner univariate function of term $q$, nondecreasing and mapping $[0,1]$ into itself.
> - $g$ — the single outer univariate function, which depends on the target.

## Proof

The source quotes this form as the version of the representation theorem it uses in the proof of its Theorem 6, and attributes it to Lorentz and to Sprecher. It does not prove it; the proof of Theorem 6 uses it to bound the width of a two-hidden-layer network at $2d+1$ units.

## Remarks

- There is no `quote` block. The arXiv rendering of [[ismailov2026addressing]] follows every displayed formula with an empty math element, so the word stream that `dlt verify` reads is broken from the first display onwards and no passage of the proof can be compared automatically. The passage is the first paragraph of the proof of Theorem 6; it was compared by hand with the text of arXiv:2408.16389 (version of 2025-12-05).
- The term $q$ computes $h_q$ on each coordinate, multiplies by the same weights $a_j$, sums the $d$ values, and applies the *same* $g$ in every term. Compared with the [[Kolmogorov-Arnold representation theorem|theorem of Kolmogorov and Arnold]], the inner functions are still independent of the target but are now nondecreasing, and the $2d+1$ outer functions collapse to one.
- The source's symbol for the coefficients is `\lambda_q`, which this wiki reserves for the strength of a penalty; this note writes $a_j$. The source also numbers the terms by $p$ and the coordinates by $q$; this note numbers the terms by $q$ and the coordinates by $j$, the wiki's index for coordinates.
- In this form only one univariate function depends on the target, and the inner functions need only be nondecreasing and continuous, not smoother. Both facts are what the width bound of [[ismailov2026addressing]] (Theorem 6) uses.
