---
type: assumption
summary: The kernel depends only on the distance between its two inputs, and near zero distance it falls below its maximum by a power of the distance.
axis: architecture
source: "[[favero2025bigger]]"
locator: "Section 4, Eq. (3); Appendix G, Eqs. (14) and (15)"
review: draft
---

The model is a kernel method whose kernel depends only on the distance between two inputs, $K(x, x') = g(\lVert x - x' \rVert)$. Near zero distance the profile $g$ has the expansion

$$g(r) = g(0) - c_K\, r^{a} + O\bigl(r^{a + \delta}\bigr), \qquad c_K, a, \delta > 0 .$$

> [!notation]
> - $g$ — the profile of the kernel: its value as a function of the distance between the two inputs.
> - $r$ — the distance between the two inputs of the kernel.
> - $c_K$ — the constant in front of the leading power of the distance.
> - $a$ — the exponent of the leading power of the distance; it says how smooth the kernel is at zero distance.
> - $\delta$ — the gap between the exponents of the first two powers of the distance.

```quote
We work with an isotropic kernel $K(x,y)=\kappa(\|x-y\|)$ and assume the local expansion $$\kappa(r)=\kappa(0)-C_{K}r^{\nu}+O(r^{\nu+\eta}),$$ (3) as $r\to 0$, where $\nu$ captures the local regularity of the kernel.
```

## Remarks

- For inputs on the unit sphere the source gives $a = 1$ for the [[Neural tangent kernel (definition)|neural tangent kernel]] of a ReLU network and $a = 2$ for random-features kernels (Appendix G). The smaller exponent is the rougher kernel.
- [[Rotationally invariant kernel with a square-integrable radial function]] is a condition on the same kind of kernel at all distances. This one is about its behaviour at small distances only.
