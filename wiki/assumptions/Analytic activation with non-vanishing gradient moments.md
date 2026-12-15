---
type: assumption
summary: The activation is analytic with polynomially bounded derivatives and the derivative products entering the analysis have non-zero Gaussian moments.
axis: architecture
source: "[[arnaboldi2024repetita]]"
locator: "Assumption 4"
review: draft
---

The activation $\varphi$ is analytic almost everywhere, and every derivative $\varphi^{(j)}$ has at most polynomial growth. For every integer $j \ge 1$ and $z \sim \mathcal{N}(0,1)$,

$$\mathbb{E}\bigl[\varphi^{(j)}(z)\,\varphi'(z)^{j-1}\bigr] \ne 0, \qquad \mathbb{E}\bigl[z\,\varphi^{(j)}(z)\,\varphi'(z)^{j-1}\bigr] \ne 0 .$$

```quote
The activation $\sigma$ is analytic almost everywhere, and $\sigma^{(n)}$ satisfies the polynomial growth assumption (3) for $n\in\mathbb{N}$ (possibly for different constants $C_{n}$). Further, for all $n\geq 1$, we have

$$\mathbb{E}_{x\sim\mathcal{N}(0,1)}\left[\sigma^{(n)}(x)\sigma^{\prime}(x)^{n-1}\right]\neq 0\quad\text{and}\quad\mathbb{E}_{x\sim\mathcal{N}(0,1)}\left[x\sigma^{(n)}(x)\sigma^{\prime}(x)^{n-1}\right]\neq 0$$
```

> [!notation]
> - $z$ — a standard normal variable, written `x` in the source.

## Remarks

- The source writes the activation as $\sigma$ and the derivative order as $n$; this note writes $\varphi$ and $j$, because the wiki reserves $\sigma$ for a standard deviation and $n$ for the number of training examples.
- The source notes that the first part of Assumption 4, analyticity with polynomially bounded derivatives, holds for virtually every activation function, while the moment conditions are more restrictive and hold for a shifted non-polynomial analytic activation after almost every shift (Lemma 1).
- This condition supplies the non-zero coefficients that make the dynamical equation for the overlap have a positive first derivative at zero.
