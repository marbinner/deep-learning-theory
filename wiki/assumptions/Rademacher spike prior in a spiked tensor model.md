---
type: assumption
summary: "The signal of an order-k spiked tensor model is a rank-one tensor of a Rademacher vector, scaled by a signal-to-noise parameter."
axis: data
source: "[[kunisky2020notes]]"
locator: "Definition 3.2 and Section 3.1"
review: draft
---

In the [[Additive Gaussian noise model]], fix an order $k\ge 2$ and a dimension $d$. The signal is the rank-one tensor $\Xi=\beta\, v^{\otimes k}$, where $v\in\mathbb{R}^d$ has independent entries uniform on $\{-1,1\}$ and $\beta>0$ is the signal-to-noise parameter.

```quote
Fix an integer $p\geq 2$. The order-$p$ spiked tensor model is the additive Gaussian noise model (Definition 2.1) with $\bm{X}=\lambda\bm{x}^{\otimes p}$, where $\lambda=\lambda(n)>0$ is a signal-to-noise parameter and $\bm{x}\in\mathbb{R}^{n}$ (the “spike”) is drawn from some probability distribution $\mathcal{X}_{n}$ over $\mathbb{R}^{n}$ (the “prior”), normalized so that $\|\bm{x}\|^{2}\to n$ in probability as $n\to\infty$. In other words:

[...]

Throughout this section we will focus for the sake of simplicity on the Rademacher spike prior, where $\bm{x}$ has i.i.d. entries $x_{i}\sim\mathsf{Unif}(\{\pm 1\})$. We focus on the problem of strongly distinguishing $\mathbb{P}_{n}$ and $\mathbb{Q}_{n}$ (see Definition 1.2), but, as is typical for high-dimensional problems, the problem of estimating $\bm{x}$ seems to behave in essentially the same way (see Section 4.2.6).
```

> [!notation]
> - $\beta$ — the signal-to-noise parameter of the spiked tensor model.
> - $v$ — the spike vector, with independent entries uniform on $\{-1,1\}$.

## Remarks

- The source writes the order as `p`, the dimension as `n`, the spike as `x`, the signal-to-noise parameter as `\lambda` and the signal as `X`; this note writes $k$, $d$, $v$, $\beta$ and $\Xi$, because $p$ is the number of parameters, $n$ the number of training examples, $x$ an input, $\lambda$ a penalty strength and $X$ the matrix of training inputs in this wiki.
- The entries of $\Xi$ are the entries of a rank-one tensor of order $k$, so $\Xi\in\mathbb{R}^N$ with $N=d^k$. The model is the special case of [[Additive Gaussian noise model]] with this prior; it is the model of [[Tensor PCA]].
- The source restricts to the Rademacher prior for simplicity in Section 3.1; it also states that the model is equivalent to the symmetric-noise version (Definition 3.2 and Appendix A.2).
