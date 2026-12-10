---
type: definition
kind: quantity
summary: The probability that flipping one coordinate changes the value of a Boolean function on a uniformly random input.
source: "[[odonnell2014analysis]]"
locator: "Definitions 2.12 and 2.13"
review: draft
---

Let $f:\{-1,1\}^{d}\to\{-1,1\}$ be a Boolean-valued function and let $i\in[d]$. Coordinate $i$ is **pivotal** at the input $x$ when $f(x)\neq f(x^{\oplus i})$, where $x^{\oplus i}$ is $x$ with coordinate $i$ flipped. The **influence** of coordinate $i$ on $f$, written $\operatorname{Inf}_{i}[f]$, is the probability over the uniform cube that $i$ is pivotal:

$$\operatorname{Inf}_{i}[f]=\mathbb{P}_{x\sim\{-1,1\}^{d}}\bigl[f(x)\neq f(x^{\oplus i})\bigr].$$

```quote
We say that coordinate $i\in[n]$ is pivotal for $f:\{-1,1\}^{n}\to\{-1,1\}$ on input $x$ if $f(x)\neq f(x^{\oplus i})$. [...] The influence of coordinate $i$ on $f:\{-1,1\}^{n}\to\{-1,1\}$ is defined to be the probability that $i$ is pivotal for a random input: $$\mathbf{Inf}_{i}[f]=\mathop{\bf Pr\/}_{{\boldsymbol{x}}\sim\{-1,1\}^{n}}[f({\boldsymbol{x}})\neq f({\boldsymbol{x}}^{\oplus i})].$$
```

> [!notation]
> - $\operatorname{Inf}_{i}[f]$ — the influence of coordinate $i$ on the Boolean function $f$: the probability that flipping coordinate $i$ changes the value of $f$.

## Remarks

- The source writes the input dimension as `n` and the influence as `\mathbf{Inf}_{i}[f]`; this wiki writes them $d$ and $\operatorname{Inf}_{i}[f]$.
- The influence of a coordinate is a property of the function alone, since the input is uniform. It is not the same as the magnitude of a Fourier coefficient: a coefficient measures the correlation of the whole function with one parity, while an influence measures how often flipping one coordinate changes the value.
- The definition generalizes to real-valued functions by replacing the probability of a change with the expected square of the discrete derivative, which the source gives as Definition 2.17.
