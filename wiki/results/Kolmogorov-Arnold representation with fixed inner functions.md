---
type: result
summary: Every continuous function on the unit cube is exactly a sum of 2d+1 values of one continuous univariate function at fixed weighted sums of fixed nondecreasing inner functions, and only that outer function depends on the target.
rigor: proved
kind: theorem
provenance: published
source: "[[ismailov2026addressing]]"
locator: "The proof of Theorem 6"
assumes: ["[[Input dimension at least two]]"]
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

```quote
The Kolmogorov-Arnold Representation Theorem (KART) is important for understanding the theoretical potential of neural networks. It states that for the unit cube $\mathbb{I}^{n},~\mathbb{I}=[0,1],~n\geq 2,$ there exist $n(2n+1)$ universal, continuous, one-variable functions $\varphi_{q,p}(x_{p}),$ $q=1,...,2n+1,$ $p=1,...,n,$ such that each function $f\in C(\mathbb{I}^{n})$ admits the precise representation [...] where $\Phi$ is a one-variable function depending on $f$. If $f$ is continuous, then $\Phi$ can be chosen to be continuous as well, if $f$ is discontinuous and bounded, then $\Phi$ is also discontinuous and bounded. If $f$ is unbounded, then $\Phi$ is also unbounded.
```

## Proof

The source quotes this form as the version of the representation theorem it uses in the proof of its Theorem 6, and attributes it to Lorentz and to Sprecher. It does not prove it; the proof of Theorem 6 uses it to build a two-hidden-layer network with $2d+1$ units in its second hidden layer that approximates $f$ to any accuracy.

## Remarks

- The quote above is not of the passage this note states: the form quoted in the first paragraph of the proof of Theorem 6 lies in a passage that `dlt verify` cannot compare automatically, because arXiv's rendering of [[ismailov2026addressing]] follows every displayed formula with an empty math element, which leaves the word stream the check reads inside a formula from the first display onwards, and that paragraph is among what the stream drops. It was compared by hand with the text of arXiv:2408.16389 (version of 2025-12-04). The quote above keeps the passages of the same paper that the stream does carry and that bear on this note: the statement of the representation in Remark 1, with the condition $n\geq 2$, and the sentence of Theorem 1 on the outer function, which is the single univariate function this note's $g$ stands for.
- The term $q$ computes $h_q$ on each coordinate, multiplies by the same weights $a_j$, sums the $d$ values, and applies the *same* $g$ in every term. Compared with the [[Kolmogorov-Arnold representation theorem|theorem of Kolmogorov and Arnold]], the inner functions are still independent of the target but are now nondecreasing, and the $2d+1$ outer functions collapse to one.
- In this form only one univariate function depends on the target, and the inner functions need only be nondecreasing and continuous, not smoother. The source's symbol for the coefficients is `\lambda_q`, which this wiki reserves for the strength of a penalty; this note writes $a_j$. The source also numbers the terms by $p$ and the coordinates by $q$; this note numbers the terms by $q$ and the coordinates by $j$, the wiki's index for coordinates.
- The source states the form of the representation on the unit cube, "For the unit cube $[0,1]^{d},~d\geq 2$", and notes that its Theorems 5 and 6 hold for any compact subset of $\mathbb{R}^{d}$, as KART is valid for compact sets in general. This note states the form on the unit cube, where the source's proof of Theorem 6 uses it.
