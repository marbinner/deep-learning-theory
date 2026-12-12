---
type: definition
kind: object
summary: A Boolean function whose non-zero Fourier monomials are built up one coordinate at a time, each resting on a monomial one coordinate below it, with the vanilla chain as its canonical member.
axis: target
source: "[[abbe2021staircase]]"
locator: "Definition 1.1; Eq. (2)"
review: draft
---

A **staircase function** is a Boolean function whose non-zero Fourier monomials are built up one coordinate at a time, each resting on a monomial one coordinate below it. Let $f^\star : \{-1,+1\}^d \to \mathbb{R}$ and write its Fourier--Walsh expansion as

$$f^\star(x) = \sum_{T \subseteq [d]} \beta_T \prod_{j \in T} x_j .$$

It satisfies the **$[1/M,M]$-staircase property** when

- every non-zero coefficient $\beta_T$ has $\lvert \beta_T \rvert \in [1/M, M]$;
- every non-zero coefficient of degree at least two rests on a non-zero coefficient one coordinate below it: for every $T$ with $\beta_T \ne 0$ and $\lvert T \rvert \ge 2$, there is $T' \subset T$ with $\lvert T \setminus T' \rvert = 1$ and $\beta_{T'} \ne 0$.

The source calls a function with at most `s` non-zero coefficients an `s`-sparse polynomial, and sparsity is a separate condition on top of the staircase property. The model this page is about takes the sparse case: the function depends on only $P$ of the $d$ coordinates, and its expansion may then be written over those coordinates as

$$f^\star(x) = \sum_{T \subseteq [P]} \beta_T \prod_{j \in T} z_j ,$$

where $z_1, \dots, z_P$ are the $P$ relevant coordinates and the other $d - P$ do not enter.

The canonical member is the **vanilla staircase**, the function $z \mapsto z_1 + z_1 z_2 + \cdots + z_1 \cdots z_P$, whose non-zero monomials are the nested products of the first $k$ coordinates for $k = 1, \dots, P$.

```quote
For any $M>1$, a function $g:\{-1,1\}^{n}\to\mathbb{R}$ satisfies the $[1/M,M]$-staircase property over the unbiased binary hypercube if: [...] for all $S\subset[n]$, if $\hat{g}(S)\neq 0$ then $|\hat{g}(S)|\in[1/M,M]$. [...] for all $S\subset[n]$, if $\hat{g}(S)\neq 0$ and $|S|\geq 2$, there is $S^{\prime}\subset S$ such that $|S\setminus S^{\prime}|=1$ and $\hat{g}(S^{\prime})\neq 0$.
```

> [!notation]
> - $P$ — the number of relevant Boolean coordinates of the target. Here $P$ counts coordinates, not parameters.
> - $z$ — a Boolean coordinate of the target; $z_1, \dots, z_P$ are the $P$ relevant Boolean coordinates, each $\pm 1$.
> - $T$ — the support of a Fourier monomial: a set of coordinates, whose monomial is $\prod_{j \in T} x_j$ over the cube and $\prod_{j \in T} z_j$ over the relevant coordinates.
> - $\beta_T$ — the Fourier--Walsh coefficient of the target on the support $T$.
> - $M$ — the bound on the non-zero Fourier coefficients: every one has absolute value in $[1/M, M]$.

## Remarks

- The definition is the one of [[abbe2021staircase]], which writes the input dimension as `n` and the target as `g`; this note writes the input dimension $d$, the target $f^\star$ and the support $T$ in the wiki's notation, and keeps the paper's $M$ in the sense it gives it.
- Definition 1.1 of the source is stated for any function on the cube, over all $2^d$ coordinates; sparsity is a second condition, with its own parameter. The page's model is the sparse case, because the theorems that follow are about targets that depend on $P$ of the $d$ coordinates.
- The condition is on the supports of the non-zero coefficients, not on their order in the expansion: each non-zero monomial of degree at least two has a non-zero monomial directly below it, obtained by dropping one coordinate, so a staircase has a chain of monomials from degree one up to its highest degree.
- A staircase function is a [[Sparse Boolean target with a merged staircase|merged-staircase target]]: ordering the monomials by degree, each adds at most one variable to the union of the earlier ones. The converse does not hold; the merged-staircase property allows an ordering that is not a chain of subsets, and it drops the bounds on the coefficients and on the number of non-zero coefficients.
- [[Leap complexity]] generalizes the number of new coordinates that one monomial may add: a staircase function has leap $1$ in the sense of [[abbe2023leap]], while a single monomial of degree $P$ has leap $P$.
- The canonical member is written $S_k$ in [[abbe2021staircase]]; this note writes it as the map $z \mapsto z_1 + \cdots + z_1 \cdots z_P$ and calls it the vanilla staircase. A parity $z_1 z_2 \cdots z_P$ is not a staircase function for $P \ge 2$, because no coefficient of degree one is non-zero.