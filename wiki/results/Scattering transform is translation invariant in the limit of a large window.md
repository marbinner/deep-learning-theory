---
type: result
summary: For an admissible wavelet whose transform is unitary the windowed scattering distance between a signal and its translate tends to zero as the averaging window grows.
rigor: proved
kind: theorem
provenance: published
source: "[[mallat2012group]]"
locator: "Theorem 2.10"
assumes: ["[[Admissible scattering wavelet]]", "[[Unitary scattering wavelet filter bank]]", "[[Scattering transform (definition)]]"]
independent-of: ["data", "target", "initialization", "objective", "algorithm", "regime"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $x$ be a square-integrable signal, let the wavelets be an [[Admissible scattering wavelet|admissible scattering wavelet]], let the wavelet transform be [[Unitary scattering wavelet filter bank|unitary]], and for a vector $c$ let $D_c$ be the translation $D_cx(u)=x(u-c)$. Then the [[Scattering transform (definition)|windowed scattering transform]] becomes translation invariant in the limit of a large window:

$$\lim_{J\to\infty}\lVert\Phi_Jx-\Phi_JD_cx\rVert=0,$$

where the norm is over the whole family of coefficients, $\lVert\Phi_Jx\rVert^2=\sum_{q}\lVert\Phi_J[q]x\rVert^2$.

> [!notation]
> - $c$ — a translation vector in $\mathbb{R}^d$.
> - $D_c$ — the translation operator that shifts a signal by $c$.

```quote
For admissible scattering wavelets which satisfy (30), Theorem 2.6 proves that $\|S_{J}[{\mathcal{P}}_{J}]f\|=\|f\|$ so $\lim_{J\rightarrow\infty}\|S_{J}[{\mathcal{P}}_{J}]f\|=\|f\|$. The following theorem proves that the limit metric is translation invariant.

#### Theorem 2.10

For admissible scattering wavelets

$$\forall f\in{\bf L}^{2}({{\mathbb{R}}}^{d})~\forall c\in{\mathbb{R}}^{d}~,~\lim_{J\rightarrow\infty}\|S_{J}[{\mathcal{P}}_{J}]f-S_{J}[{\mathcal{P}}_{J}]L_{c}f\|=0~.$$
```

## Proof

In the source, the proof of Theorem 2.10 bounds the translation error by a factor times the norm of the family of internal coefficients through Lemma 2.11, and then removes the assumption of a finite weighted norm of $x$ by a density argument.

## Remarks

- The source writes the signal as `f` and the translation as `L_c`; the statement translates them to $x$ and $D_c$.
- The source states the theorem for admissible wavelets; its proof uses the norm preservation of Theorem 2.6, which requires the unitary wavelet transform of [[Unitary scattering wavelet filter bank]].
- The convergence is of the distance between the two representations, not of the representations themselves: the coefficients of a translated signal need not converge pointwise. What converges is the metric that the scattering transform induces.
- The scale $2^J$ is the averaging window. At finite $J$ the transform is only approximately invariant to translations much smaller than the window, as [[bruna2013invariant]] says in Section II-B.
