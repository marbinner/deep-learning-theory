---
type: assumption
summary: The target is a function on the unit cube whose L2 Sobolev norm of integer order s is at most one, so its weak derivatives up to order s are square-integrable.
axis: target
source: "[[mao2026neural]]"
locator: "Definition 5 and Theorem 10"
review: draft
---

The target $f^\star$ lies in the unit ball of the $L_2$ Sobolev space $\mathcal{W}^{s,2}([0,1]^{d})$ of [[L2 Sobolev space|L2 Sobolev space]] of integer order $s\ge1$: it belongs to $\mathcal{W}^{s,2}([0,1]^{d})$ and its norm there is at most one. The order $s$ and the dimension $d$ are fixed by the statement that uses the condition; the source writes the space as `\mathcal{H}^r(\Omega)` with `\Omega=[0,1]^d` and calls its unit ball $\mathbb{B}(\mathcal{H}^{s}(\Omega))$.

```quote
Given $r,d\in\mathbb{N}$ and $\Omega\subset\mathbb{R}^{d}$ with nonempty interior, [...] The following sharp entropy estimate for Sobolev spaces can be found in [39]). [...] Let $W=d3^{d+3}$, $n\geq 29+d3^{d+3}$, $M=2^{C_{4}n}$ for some constant $C_{4}=C_{4}(d)$, and $\Omega=[0,1]^{d}$, then the function $$T_{n}(f)=\arg\min\limits_{g\in\Sigma_{W,n}(M)}\|f-g\|_{L^{2}(\Omega)}$$ satisfies $$\sup\limits_{f\in\mathbb{B}(\mathcal{H}^{r}(\Omega))}\left\|T_{n}(f)-f\right\|_{L^{2}(\Omega)}\lesssim N^{-\frac{2r}{d}},\quad f\in\mathbb{B}(\mathcal{H}^{r}(\Omega)),$$ (4.17) where $N$ is the total number of parameters.
```

> [!notation]
> - $\mathbb{B}(\mathcal{W}^{s,2}([0,1]^{d}))$ — the unit ball of the $L_2$ Sobolev space of order $s$ on the unit cube.
> - $s$ — the order of smoothness: the number of derivatives that the Sobolev norm bounds.

## Remarks

- The source writes the space as `\mathcal{H}^r(\Omega)`; this wiki uses $\mathcal{W}^{s,2}$ to keep $\mathcal{H}$ for reproducing kernel Hilbert spaces and to parallel the $L^\infty$ Sobolev space.
- The set is evaluated in $L^2([0,1]^d)$, the norm of the cube, not against the standard Gaussian measure.
