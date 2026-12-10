---
type: definition
kind: object
summary: The unique representation of a real-valued function on the Boolean cube as a multilinear polynomial in the parity functions.
source: "[[odonnell2014analysis]]"
locator: "Theorem 1.1"
review: draft
---

Let $d$ be the input dimension and let $f:\{-1,1\}^{d}\to\mathbb{R}$ be a real-valued function on the Boolean cube. The **Fourier expansion** of $f$ is its unique representation as a real multilinear polynomial

$$f(x)=\sum_{A\subseteq[d]}\widehat{f}(A)\,\chi_{A}(x),\qquad \chi_{A}(x)=\prod_{i\in A}x_{i},$$

where the sum runs over the subsets $A$ of the coordinates. The real number $\widehat{f}(A)$ is the **Fourier coefficient** of $f$ on $A$, and the collection of the coefficients is the **Fourier spectrum** of $f$.

```quote
Every function $f:\{-1,1\}^{n}\to\mathbbm R$ can be uniquely expressed as a multilinear polynomial, $$f(x)=\sum_{S\subseteq[n]}\widehat{f}(S)\,x^{S}.$$ This expression is called the Fourier expansion of $f$, and the real number $\widehat{f}(S)$ is called the Fourier coefficient of $f$ on $S$. Collectively, the coefficients are called the Fourier spectrum of $f$.
```

> [!notation]
> - $A$ — a subset of the coordinates $[d]$; the parity function $\chi_{A}$ is the product of the coordinates in $A$.
> - $\chi_{A}$ — the parity function on the set $A$: $\chi_{A}(x)=\prod_{i\in A}x_{i}$, with $\chi_{\emptyset}(x)=1$.
> - $\widehat{f}(A)$ — the Fourier coefficient of $f$ on the set $A$.

## Remarks

- The source writes the input dimension as `n`; this wiki writes it $d$, the input dimension.
- The expansion exists and is unique for every real-valued function on the cube, not only for Boolean-valued ones. A Boolean-valued function is the special case in which $f(x)\in\{-1,1\}$ for every $x$.
- The monomial $x^{S}$ of the source is the parity function $\chi_{A}$ here. Since $x_{i}^{2}=1$ on the cube, every function has exactly one multilinear representation.
