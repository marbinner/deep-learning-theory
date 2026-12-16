---
type: assumption
summary: "The target regression function lies in a Hölder class with bounded partial derivatives up to its integer part and Hölder-continuous top derivatives."
axis: target
source: "[[christie2024symmetry]]"
locator: "Section 2.1"
review: draft
---

The target $f^\star$ lies in the $(M,\beta)$-Hölder class $\mathcal{F}(M,\beta)$ on $\mathcal{X}$ for some $\beta>0$ and $M>0$. Thus $f^\star$ has bounded partial derivatives up to order $k=\lfloor\beta\rfloor$, and its partial derivatives of order $k$ are $(\beta-k)$-Hölder continuous; the sum of the suprema of the derivatives up to order $k$ and the Hölder seminorms of order $k$ is at most $M$.

```quote
This paper will focus on the the $(L,\beta)$-Hölder class for $\mathcal{F}$, which we now define. This class is useful because it provides a direct route to Proposition 4.2 later. Recall that a function $f$ is $\beta$-Hölder smooth if $f$ has bounded partial derivatives up to order $k=\lfloor\beta\rfloor$ (i.e., the largest integer not larger than $\beta$) that are bounded, and for which the $k^{th}$ partial derivatives are $(\beta-k)$-Hölder continuous (which means that there exists an $A$ such that $|a(x)-a(y)|\leq Ad(x,y)^{\beta-k}$ for all $x,y\in\mathcal{X}$). We can then define the Hölder class as:

$$\mathcal{F}(L,\beta)=\Big\{f:\in L^{2}(\mathcal{X}):\sum_{\alpha:0\leq|\alpha|\leq k}\|\partial^{\alpha}f\|_{\infty}+\sum_{\alpha:|\alpha|=k}\sup_{x\neq y\in\mathcal{X}}\tfrac{|(\partial^{\alpha}f)(x)-(\partial^{\alpha}f)(y)|}{d(x,y)^{\beta-k}}\leq L\Big\}$$

(2.2)

where the multi-indices $\alpha=(\alpha_{1},\dots,\alpha_{d})\in\mathbb{Z}_{\geq 0}^{d}$ have $|\alpha|=\sum_{i}\alpha_{i}$, and the partial derivatives $\partial^{\alpha}$ are given by $\partial^{\alpha_{1}}\partial^{\alpha_{2}}\cdots\partial^{\alpha_{d}}$.
```

> [!notation]
> - $M$ — the Hölder radius of the function class; the source writes it `L`.
> - $\beta$ — the Hölder smoothness exponent.
> - $\psi$ — the rate factor $n^{-2\beta/(2\beta+d)}$, written $\psi_n^{\beta,d}$.

## Remarks

- The source writes the Hölder radius as `L`; this note writes $M$, because the wiki uses `L` for the depth of a network.
- The exponent $\beta$ enters the rate through $\psi_n^{\beta,d}=n^{-2\beta/(2\beta+d)}$, where $d$ is the dimension of $\mathcal{X}$.
