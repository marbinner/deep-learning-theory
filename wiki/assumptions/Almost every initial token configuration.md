---
type: assumption
summary: "The initial tokens are any configuration on the sphere outside a set of Lebesgue measure zero."
axis: data
source: "[[geshkovski2025mathematical]]"
locator: "Theorem 4.1"
review: draft
---

The initial configuration $(x_i(0))_{i \in [N]}$ of the [[self-attention flow of tokens on the sphere]] is any point of $(\mathbb{S}^{d-1})^N$ outside a set of Lebesgue measure zero. The clustering theorems of the source hold for such configurations and not for every one: the source recalls that a known result gives convergence to an antipodal configuration, in which $N-1$ tokens converge to a point $x^\star$ and the last to $-x^\star$, and shows that this is non-generic.

```quote
Let $d,n\geq 2$. For Lebesgue almost any initial sequence $(x_{i}(0))_{i\in[n]}\in(\mathbb{S}^{d-1})^{n}$, there exists some point $x^{*}\in\mathbb{S}^{d-1}$ such that the unique solution $(x_{i}(\cdot))_{i\in[n]}\in C^{0}(\mathbb{R}_{\geq 0};(\mathbb{S}^{d-1})^{n})$ to the corresponding Cauchy problem for (4.1) satisfies

$$\lim_{t\to+\infty}x_{i}(t)=x^{*}$$

for any $i\in[n]$.
```

## Remarks

- The condition is on the data: the initial tokens are the input of the flow, and it excludes a null set of inputs.
- It is not the same as drawing the tokens at random. [[Initial tokens uniform on the sphere]] gives a probability distribution on the initial configuration and yields conclusions that hold almost surely; this condition is about Lebesgue measure on the product of spheres and holds for the theorems stated for a fixed initial configuration.
