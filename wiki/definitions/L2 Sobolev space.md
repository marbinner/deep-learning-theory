---
type: definition
kind: object
summary: The space of functions on a domain whose weak derivatives up to an integer order are square-integrable, with the sum of their squared L2 norms as squared norm.
source: "[[mao2026neural]]"
locator: "Definition 5"
review: draft
---

For an integer $s\ge1$ and a domain $U\subset\mathbb{R}^d$ with nonempty interior, the **$L_2$ Sobolev space** $\mathcal{W}^{s,2}(U)$ is the set of functions $f\in L^2(U)$ whose weak derivatives of every order up to $s$ lie in $L^2(U)$; its norm is the square root of the sum of the squared $L^2$ norms of $f$ and those derivatives. The source writes this space as $\mathcal{H}^{s}(U)$.

```quote
Given $r,d\in\mathbb{N}$ and $\Omega\subset\mathbb{R}^{d}$ with nonempty interior, $$\mathcal{H}^{r}(\Omega):=\{f\in L^{2}(\Omega):~\|f\|_{\mathcal{H}^{r}(\Omega)}<\infty\},$$ where $$\|f\|_{\mathcal{H}^{r}(\Omega)}:=\Big(\|f\|_{L^{2}(\Omega)}^{2}+\sum\limits_{\bm{s}\in\mathbb{N}^{d},\ 1\leq\|\bm{s}\|_{1}\leq r}\|D^{\bm{s}}f\|_{L^{2}(\Omega)}^{2}\Big)^{\frac{1}{2}},$$ The following sharp entropy estimate for Sobolev spaces can be found in [39]).
```

> [!notation]
> - $\mathcal{W}^{s,2}(U)$ — the $L_2$ Sobolev space of order $s$ on $U$; the source writes it `\mathcal{H}^r(\Omega)`.
> - $s$ — the order of smoothness: the number of derivatives that the Sobolev norm bounds.
> - $U$ — the domain of the functions, which is the unit cube in the statements here; the source writes it `\Omega`.

## Remarks

- The source writes the order as `r` and the space as `\mathcal{H}^r(\Omega)`; this wiki reserves $\mathcal{H}$ for a reproducing kernel Hilbert space and uses the notation $\mathcal{W}^{s,2}$ parallel to the $L^\infty$ Sobolev space $\mathcal{W}^{s,\infty}$ of [[Sobolev space (definition)|Sobolev space (definition)]].
- Only functions on a bounded domain with Lipschitz boundary are covered by the entropy estimate the source quotes; the cube $[0,1]^d$ is such a domain.
