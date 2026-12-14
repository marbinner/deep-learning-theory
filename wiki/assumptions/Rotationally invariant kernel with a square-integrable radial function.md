---
type: assumption
summary: The kernel is rotationally invariant on the sphere and its radial function is square integrable against the one-dimensional projection of the uniform measure on the sphere.
axis: architecture
source: "[[ghorbani2021linearized]]"
locator: "Section 3.1, Theorem 3"
review: draft
---

Let the inputs be uniform on the sphere $\mathbb{S}^{d-1}(\sqrt{d})$ and let the kernel be rotationally invariant, $K(x, x') = h(x^\top x' / d)$ for a function $h$. The radial function satisfies the source's condition that $h$ evaluated along the first coordinate, $h(\langle e_1, \cdot \rangle/\sqrt{d})$, is square integrable on the sphere,

$$h(\langle e_1, \cdot \rangle/\sqrt{d}) \in L_2\left(\mathbb{S}^{d-1}(\sqrt{d})\right),$$

which is square integrability of $h$ against the one-dimensional projection of the uniform measure on the sphere, not against the measure on the sphere itself.

```quote
Assume $h_{n}(\langle{\bm{e}}_{1},\,\cdot\,\rangle/\sqrt{d})\in L^{2}(\mathbb{S}^{d-1}(\sqrt{d}))$. Then for any $\varepsilon>0$, with high probability as $d\to\infty$, we have

[...]

The condition $\sigma_{d}(\langle{\bm{e}}_{1},\cdot\rangle)\in L^{2}(\mathbb{S}^{d-1}(\sqrt{d}))$ can also be rewritten as $\sigma_{d}\in L^{2}({\mathbb{R}},\tau^{1}_{d-1})$, where $\tau^{1}_{d-1}$ is the one-dimensional projection of the uniform measure over $\mathbb{S}^{d-1}(\sqrt{d})$.
```

> [!notation]
> - $h$ — the radial function of the kernel: $K(x, x') = h(x^\top x' / d)$; the source writes it `h_d`, which may depend on the dimension.
> - $\tau^1_{d-1}$ — the one-dimensional projection of the uniform measure on the sphere $\mathbb{S}^{d-1}(\sqrt{d})$: the distribution of $\langle x, e_1 \rangle$ for $x$ uniform on the sphere.
> - $e_1$ — the first standard basis vector of $\mathbb{R}^d$: the coordinate along which the one-dimensional projection of the uniform measure on the sphere is taken; the source writes it as `e`.
## Remarks

- The source writes the kernel as `H` and its radial function as `h_d`, which may depend on the dimension; this wiki writes $K$ and $h$ because `H` is the Hessian. Theorem 3 states the condition with a subscript `h_n`, which the section's own kernel $H_d(x_1,x_2)=h_d(\langle x_1,x_2\rangle/d)$ and Remark 2.1 show is the section's radial function; the quote keeps it as the paper has it.
- By Remark 2.1 of the source the condition holds whenever $h$ is bounded on $[-\sqrt d, \sqrt d]$, and whenever $h$ is square integrable with respect to the Lebesgue measure there, since the density of the one-dimensional projection $\tau^1_{d-1}$ is bounded; it holds in particular for the random features kernel and the neural tangent kernel of an activation in $L_2$.
- The condition restricts the function class the kernel method ranges over, so the wiki files it under `architecture`; it is the square-integrability half of the source's Assumption 3(a) for kernel ridge regression, stated for the lower bound of Theorem 3, which asks nothing of the kernel beyond it.
- Rotation invariance alone is not this condition: [[Rotational invariance (definition)]] fixes the form of the kernel, and this note adds the integrability the theorem's proof uses. The two together are what the source's Theorem 3 assumes of the kernel.
