---
type: result
summary: For an admissible wavelet the windowed scattering transform of a compactly supported signal is Lipschitz continuous to deformations, with an error bounded by the deformation gradient and the Hessian.
rigor: proved
kind: corollary
provenance: published
source: "[[mallat2012group]]"
locator: "Corollary 2.15 and the paragraph after it"
assumes: ["[[Admissible scattering wavelet]]", "[[Scattering transform (definition)]]"]
independent-of: ["data", "target", "initialization", "objective", "algorithm", "regime"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $x$ be a square-integrable signal of compact support, let the wavelets be an [[Admissible scattering wavelet|admissible scattering wavelet]], and let $T_\tau$ be the deformation $T_\tau x(u)=x(u-\tau(u))$ of $x$ by a twice continuously differentiable displacement field $\tau$ with $\lVert\nabla\tau\rVert_\infty\le 1/2$. Take the scale $2^J$ of the [[Scattering transform (definition)|window]] with $2^J\ge\lVert\tau\rVert_\infty/\lVert\nabla\tau\rVert_\infty$, and let $\Xi_{J,k}$ be the family of windowed scattering coefficients over the paths of length less than $k$. Then

$$\lVert\Xi_{J,k}x-\Xi_{J,k}T_\tau x\rVert\le C\,k\,\lVert x\rVert\bigl(\lVert\nabla\tau\rVert_\infty+\lVert\nabla^2\tau\rVert_\infty\bigr),$$

where $C$ is a constant that depends on the support of $x$.

> [!notation]
> - $\tau$ — the displacement field of the deformation, a twice continuously differentiable map on $\mathbb{R}^d$.
> - $T_\tau$ — the deformation operator that maps $x$ to $x(u-\tau(u))$.
> - $\Xi_{J,k}$ — the family of windowed scattering coefficients over paths of length less than $k$.
> - $C$ — a constant that depends on the support of $x$.

```quote
For any compact $\Omega\subset{\mathbb{R}}^{d}$ there exists $C$ such that for all $f\in{\bf L}^{2}({{\mathbb{R}}}^{d})$ supported in $\Omega$ with $\|U[{\mathcal{P}}_{J}]f\|_{1}<\infty$ and for all $\tau\in{\mathbf{C}^{2}}({{\mathbb{R}}}^{d})$ with $\|\nabla\tau\|_{\infty}\leq 1/2$, if $2^{J}\geq\frac{\|\tau\|_{\infty}}{\|\nabla\tau\|_{\infty}}$ then $$\|S_{J}[{\mathcal{P}}_{J}]L_{\tau}f-S_{J}[{\mathcal{P}}_{J}]f\|\leq C\,\|U[{\mathcal{P}}_{J}]f\|_{1}\,\Bigl(\|\nabla\tau\|_{\infty}+\|{H}\tau\|_{\infty}\Bigr)~.$$ (64)
```

## Proof

In the source, Corollary 2.15 derives the bound from Theorem 2.12; the theorem bounds the distance by the mixed norm of the internal coefficients times the deformation error of equation (50), and the paragraph after Corollary 2.15 replaces that mixed norm by $k\lVert x\rVert$ when only paths of length less than $k$ are kept.

## Remarks

- The source writes the signal as `f`, the deformation as `L_\tau`, the Hessian as `H\tau` and the path-length bound as `m`. The statement translates them to $x$, $T_\tau$, $\nabla^2\tau$ and $k$, because $m$ is the width in this wiki.
- The bound has two terms: a translation term proportional to $2^{-J}\lVert\tau\rVert_\infty$, which the choice of scale makes negligible, and a deformation term proportional to the gradient and the Hessian. The deformation term does not vanish as the window grows, which is the content of the stability.
- The theorem is about a deterministic deformation of a fixed signal. It says nothing about the distribution of the signals or about a trained network.
