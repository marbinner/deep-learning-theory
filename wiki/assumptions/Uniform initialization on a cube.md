---
type: assumption
aliases: [Uniform initialization on a cube, Random initialization in a box]
summary: The initialization is drawn from a distribution whose mass lies almost entirely in an axis-aligned box of fixed side length.
axis: initialization
source: "[[du2017gradient]]"
locator: "Section 4, Corollary 4.3"
review: draft
---

The initialization $\theta_0$ of training is drawn from a distribution $\nu$ on $\mathbb{R}^p$ that puts most of its mass in an axis-aligned box of side length $2R$ centred at a point $z$: for every failure probability $\delta > 0$ there is an $R$ with

$$\nu\bigl(B_\infty(z, R)\bigr) \ge 1 - \delta ,$$

where $B_\infty(z,R)$ is the box $\{z\} + [-R,R]^p$. The uniform distribution on the cube $[-1,1]^p$ is the case $\delta = 0$, and a centred Gaussian $\mathcal{N}(0, \sigma^2 I_p)$ satisfies it with $R = \sigma \log p$, except with probability at most the reciprocal of a polynomial in $p$.

```quote
Let $B_{\infty}(\mathbf{z},R)=\{\mathbf{z}\}+[-R,R]^{d}$ be the $\ell_{\infty}$ ball of radius $R$ centered at $\mathbf{z}$. Then for any initialization distribution $\nu$ that satisfies $\nu(B_{\infty}(\mathbf{z},R))\geq 1-\delta$ for any $\delta>0$, the conclusion of Theorem 4.1 holds with probability at least $1-\delta$.
```

> [!notation]
> - $z$ — the centre of the box the initialization mass lies in.
> - $\nu$ — the distribution the initialization is drawn from.
> - $\delta$ — the probability with which a statement about the initialization may fail.
> - $\mathrm{poly}$ — a quantity bounded by a polynomial of the quantities written in its argument.

## Remarks

- The source writes the dimension `d`, the box `B_∞(z, R)` and the centre `z`; the wiki writes $p$ and keeps $z$ and $R$ as the centre and the half-side of the box.
- This is a condition on where the initialization lies, not on its shape: it is what makes the exponential-time result of [[Gradient descent takes exponential time to escape a chain of strict saddles]] apply beyond one particular distribution, and the source's Section 3 examples show that an initialization uniform on an extremely thin band around the saddle's stable direction, or on a far-away band that drains into it, defeats gradient descent.
- The Gaussian case is the source's illustration of the condition and not part of it: it states that a centred Gaussian puts mass at least $1 - 1/\mathrm{poly}(p)$ in the box of radius $\sigma \log p$, so the failure probability there is the reciprocal of a polynomial in the dimension and tends to zero with it.
- It does not say the initialization is random: a distribution concentrated at one point of the box satisfies it; the source's Section 3 pathological examples are uniform distributions on a thin band or on a far-away band, not point masses.