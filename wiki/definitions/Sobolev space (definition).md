---
type: definition
kind: object
summary: The space of functions on the cube whose weak derivatives up to a given order are bounded, with the largest such derivative as its norm.
source: "[[yarotsky2017error]]"
locator: "Section 3.2"
review: draft
---

Let $s \ge 1$ be an integer and $d$ the input dimension. The **Sobolev space** $\mathcal{W}^{s,\infty}([0,1]^d)$ is the space of functions $f : [0,1]^d \to \mathbb{R}$ that are essentially bounded on the cube together with all their weak derivatives up to order $s$. Its norm, written $\lVert f \rVert_{\mathcal{W}^{s,\infty}}$, is the largest essential supremum over the cube of a weak derivative of order at most $s$, so $\lVert f \rVert_{\mathcal{W}^{s,\infty}} \le 1$ bounds the function and each of those derivatives by one. The space can equivalently be described as the functions with $s-1$ continuous derivatives whose derivatives of order $s-1$ are Lipschitz continuous, so $s = 1$ is the space of Lipschitz functions on the cube. The unit ball of the space, $\lVert f \rVert_{\mathcal{W}^{s,\infty}} \le 1$, is the class of targets that the results on this page assume.

> [!notation]
> - $s$ — the order of smoothness: the number of derivatives that the Sobolev norm bounds.
> - $\mathcal{W}^{s,\infty}([0,1]^d)$ — the Sobolev space of order $s$ on the cube $[0,1]^d$: the functions whose weak derivatives up to order $s$ are essentially bounded.

```quote
Recall that $\mathcal{W}^{n,\infty}([0,1]^{d})$ is defined as the space of functions on $[0,1]^{d}$ lying in $L^{\infty}$ along with their weak derivatives up to order $n$. The norm in $\mathcal{W}^{n,\infty}([0,1]^{d})$ can be defined by $$\|f\|_{\mathcal{W}^{n,\infty}([0,1]^{d})}=\max_{\mathbf{n}:|\mathbf{n}|\leq n}\esssup_{\mathbf{x}\in[0,1]^{d}}|D^{\mathbf{n}}f(\mathbf{x})|,$$ where $\mathbf{n}=(n_{1},\ldots,n_{d})\in\{0,1,\ldots\}^{d}$, $|\mathbf{n}|=n_{1}+\ldots+n_{d}$, and $D^{\mathbf{n}}f$ is the respective weak derivative. [...] The space $\mathcal{W}^{n,\infty}([0,1]^{d})$ can be equivalently described as consisting of the functions from $C^{n-1}([0,1]^{d})$ such that all their derivatives of order $n-1$ are Lipschitz continuous.
```

## Remarks

- The source writes the order of smoothness as `n`; here it is $s$, because $n$ is the number of samples throughout this wiki.
- The source writes the space as `\mathcal{W}^{n,\infty}([0,1]^d)`, with the same calligraphic $\mathcal{W}$ used here.
- Only the cube is treated: the source fixes the domain to $[0,1]^d$, and the results on this page are stated for it. The constants of those results depend on the domain.
