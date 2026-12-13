---
type: assumption
summary: The residual block is twice continuously differentiable, vanishes at the zero state, and has all its first and second derivatives in the state and the parameters uniformly bounded.
axis: architecture
source: "[[feng2026law]]"
locator: "Assumption 2.2 (ii)"
review: draft
---

The residual block $F$ of an [[Inverse-depth scaling of residual blocks|inverse-depth residual network]] belongs to $C^2$, satisfies $F(0, \theta) = 0$ for every parameter $\theta$, and there is a constant $C_F < \infty$ such that

$$\lVert D_z F(z,\theta)\rVert + \lVert D_\theta F(z,\theta)\rVert + \lVert D_z^2 F(z,\theta)\rVert + \lVert D_\theta D_z F(z,\theta)\rVert + \lVert D_\theta^2 F(z,\theta)\rVert \le C_F$$

for all $(z, \theta)$. The bound is uniform in the state and in the parameters: the block and its first and second derivatives do not grow anywhere.

```quote
The residual block $\phi:\mathbb{R}^{d_{z}}\times\mathbb{R}^{d_{\theta}}\to\mathbb{R}^{d_{z}}$ belongs to $C^{2}$, satisfies [...] and there exists a constant $C_{\phi}<\infty$ such that [...]
```

> [!notation]
> - $C_F$ — the uniform bound on the block and on its first and second derivatives in the state and the parameters. The source writes it `C_\phi`.
> - $D$ — the derivative: $D_z$ the derivative in the state, $D_\theta$ the derivative in the parameters, as the source writes them.
> - $f_1$, $f_2$, $f_3$, $f_4$ — bounded maps in the source's third example of an admissible block, $f_1(\xi)\,f_3\bigl(f_2(\nu)\,f_4(z)\bigr)$.
> - $\xi$, $\nu$ — the trainable arguments of the maps $f_1$ and $f_2$ in that example; $z$ the state and $W$ a trainable weight matrix.

## Remarks

- The bound on $D_z F$ together with $F(0,\theta)=0$ gives the linear growth $\lVert F(z,\theta)\rVert \le C_F \lVert z\rVert$ that the well-posedness proofs use (condition (12) of the source).
- The source's Assumption 2.2 has two further parts, which are conditions on other parts of the setup and are stated as their own notes here: the compact support of the data distribution (Assumption 2.2 (i)) and the finite second moments and depth-Lipschitz continuity of the initial path law (Assumption 2.2 (iii), condition (11) of the source), which belong to [[Depth-dependent independent layer initialization from a path law]].
- The central limit theorem of the source needs one more derivative: the block three times continuously differentiable with all third derivatives uniformly bounded ([[Smooth residual block with bounded third derivatives]], its Assumption 4.2, which implies this condition).
- The source's admissible examples are blocks with bounded weight parameterizations — fixed nonlinear features with trainable coefficients, nonlinear features with trainable biases, and blocks of the form $f_1(\xi)\,f_3\bigl(f_2(\nu)\,f_4(z)\bigr)$ with $f_1$, $f_2$, $f_3$, $f_4$ bounded and three times continuously differentiable — for which the bounds follow from the product and chain rules (Section 2.3). A block such as $W_2\,f_3(W_1 z)$ with unconstrained trainable weights fails the uniform bounds (Section 5).