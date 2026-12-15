---
type: definition
kind: quantity
summary: The Fourier coefficient of a function at a frequency, and the sense in which a component of a function is at low or high frequency.
source: "[[xu2020frequency]]"
locator: "Section 2"
review: draft
---

For a function $f:\mathbb{R}^d\to\mathbb{R}$ and a frequency $\omega\in\mathbb{R}^d$, the **Fourier coefficient** at $\omega$ is

$$\tilde f(\omega)=\frac{1}{n}\sum_{i=1}^{n}f(x_i)\,\mathrm{e}^{-\mathrm{i}2\pi\,\omega^\top x_i},$$

the non-uniform discrete Fourier transform on the training inputs $x_1,\dots,x_n$. A component is at low frequency when $\lVert\omega\rVert$ is small, and at high frequency when it is large. For a one-variable function sampled on an evenly spaced grid, $\omega$ is real at integer frequencies and this is the discrete Fourier transform of the sample.

```quote
In all our experiments, we consistently consider the response frequency defined for the mapping function $g$ between inputs and outputs, say $\mathbb{R}^{d}\to\mathbb{R}$ and any $\vec{k}\in\mathbb{R}^{d}$ via the standard nonuniform discrete Fourier transform (NUDFT) [...] which is a natural estimator of frequency composition of $g$.
```

> [!notation]
> - $\omega$ — the frequency: a real number for a function of one variable, and a vector in $\mathbb{R}^d$ for a function of $d$ variables.
> - $\tilde f(\omega)$ — the Fourier coefficient of $f$ at the frequency $\omega$.

## Remarks

The source calls this the *response frequency* of the input-output mapping, to distinguish it from the frequency of an image as a signal over pixels. It writes the coefficient as `\hat{f}(k)` and the frequency as `k`; this wiki writes $\tilde f(\omega)$ and $\omega$. The source sums over $i$ from $0$ to $n-1$; this wiki sums over $i$ from $1$ to $n$, which is the same $n$ terms.