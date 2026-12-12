---
type: definition
kind: property
summary: The property of a family of random matrices whose joint moments converge, as the size tends to infinity, to the moments that free probability prescribes for freely independent non-commutative random variables with the same marginal spectra.
source: "[[collins2022asymptotic]]"
locator: "Section 2.3, Definitions 2.5 and 2.7"
review: draft
---

> [!notation]
> - $A$ — a random matrix of the family whose asymptotic freeness is defined; the family is $A_1, \dots, A_k$.
> - $N$ — the size of the matrices of the family, sent to infinity.
> - $P$ — a non-commutative polynomial in the matrix entries.
> - $\tau$ — the normalized trace, the state of the non-commutative probability space.
> - $\mathfrak{A}$ — the non-commutative probability space, an algebra with the trace $\tau$.
> - $a$ — an element of the algebra whose trace is zero in the definition of freeness.

A family of $N \times N$ random matrices $A_1^{(N)}, \dots, A_k^{(N)}$ is **asymptotically free** when, as $N \to \infty$, the joint moments of every product of entries from the family converge to the moments that [[Free probability and random matrices|free probability]] prescribes for $k$ freely independent non-commutative random variables with the same limiting spectral distributions. Concretely, the paper's Definition 2.7 says: there is a family $(a_i)$ in a non-commutative probability space $(\mathfrak{A}, \tau)$ whose $k$-tuples are free, and for every non-commutative polynomial $P$ in the entries of the $A_i$ and their adjoints, $\operatorname{tr} P(A_1^{(N)}, \dots, A_k^{(N)})$ converges, almost surely, to $\tau(P(a_1, \dots, a_k))$, the trace of the same polynomial in those free elements: the mixed cumulants of a free family vanish, so every joint moment is a polynomial in the marginal moments.

```quote
(Freeness) Let $(\mathfrak{A},\tau)$ be a NCPS. Let $\mathfrak{A}_{1},\dots,\mathfrak{A}_{k}$ be subalgebras having the same unit as $\mathfrak{A}$. They are said to be free if the following holds: for any $n\in\mathbb{N}$, any sequence $j_{1},\dots,j_{n}\in[k]$, and any $a_{i}\in\mathfrak{A}_{j_{i}}$ ($i=1,\dots,k$) with

(2.23) $\displaystyle\tau\left(a_{i}\right)=0\ (i=1,\dots,n),$

(2.24) $\displaystyle j_{1}\neq j_{2},j_{2}\neq j_{3},\dots,j_{n-1}\neq j_{n},$

the following holds true:

(2.25) $\displaystyle\tau\left(a_{j_{1}}a_{j_{2}}\dots a_{j_{n}}\right)=0.$

Besides, elements in $\mathfrak{A}$ are said to be free iff the unital subalgebras that they generate are free.

[...]

It is then said to be almost surely asymptotically free as $N\to\infty$ if the following two conditions are satisfied.

1. There exist a family $(a_{i})_{i\in I}$ of elements in $\mathfrak{A}$ such that the following $k$ tuple is free:

(2.29) $\displaystyle(a_{i}\mid i\in I_{1}),\dots,(a_{i}\mid i\in I_{k}).$

2. For every $P\in\mathbb{C}\langle X_{1},\dots,X_{|I|}\rangle$,

(2.30) $\displaystyle\lim_{N\to\infty}\tr\left(P\left(A_{1}(N),\dots,A_{|I|}(N)\right)\right)=\tau\left(P\left(a_{1},\dots,a_{|I|}\right)\right),$

almost surely, where $|I|$ is the number of elements of $I$.
```

## Remarks

- Asymptotic freeness is a property of the family and of the limit, not of any finite size: at finite $N$ the matrices are dependent through the trace, and freeness appears only in the limit of the joint moments.
- Independent Haar unitary (or orthogonal) matrices are asymptotically free from each other and from symmetric random matrices with a limit joint distribution (the paper's Proposition 2.8), in particular from deterministic matrices; this is the fact that makes the Haar orthogonal initialization of [[collins2022asymptotic]] work. For Gaussian initialization, the paper's introduction says freeness is proven or treated in its references [6, 29, 30, 16], its Section 6 singles out [6] and [29, 30] as proving it for Gaussian initialization, and its own proof "covers and generalizes the GOE case".
- The definition above is the source's free independence of elements of a non-commutative probability space; the asymptotic statement adds the convergence of the traces of the matrices to those moments as the size grows.