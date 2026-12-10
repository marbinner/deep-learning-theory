---
type: result
summary: For an admissible wavelet whose transform is unitary the windowed scattering transform preserves the energy of every square-integrable signal, and the energy carried by paths of a fixed length tends to zero as the length grows.
rigor: proved
kind: theorem
provenance: published
source: "[[mallat2012group]]"
locator: "Theorem 2.6"
assumes: ["[[Admissible scattering wavelet]]", "[[Unitary scattering wavelet filter bank]]", "[[Scattering transform (definition)]]"]
independent-of: ["data", "target", "initialization", "objective", "algorithm", "regime"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $x$ be a square-integrable signal, let the wavelets be an [[Admissible scattering wavelet|admissible scattering wavelet]], and let the wavelet transform be [[Unitary scattering wavelet filter bank|unitary]]. Then for every scale $2^J$ the [[Scattering transform (definition)|windowed scattering transform]] preserves the energy of $x$:

$$\sum_{k=0}^{\infty}\sum_{q\in\Lambda_J^k}\lVert\Phi_J[q]x\rVert^2=\lVert x\rVert^2,$$

where $\Lambda_J^k$ is the set of paths of length $k$ whose indices lie in $\Lambda_J$ and $\lVert\Phi_J[q]x\rVert^2=\int|\Phi_J[q]x(u)|^2\,\mathrm{d}u$. The energy of the paths of length $k$ tends to zero as $k$ grows:

$$\lim_{k\to\infty}\sum_{n=k}^{\infty}\sum_{q\in\Lambda_J^n}\lVert\Phi_J[q]x\rVert^2=0.$$

```quote
If the wavelet is admissible then $$\forall f\in{\bf L}^{2}({{\mathbb{R}}}^{d})~~,~~\lim_{m\rightarrow\infty}\|U[{\Lambda}^{m}_{J}]f\|^{2}=\lim_{m\rightarrow\infty}\sum_{n=m}^{\infty}\|S_{J}[{\Lambda}^{n}_{J}]f\|^{2}=0$$ (31) and $$\|S_{J}[{\mathcal{P}}_{J}]f\|=\|f\|~.$$ (32)
```

## Proof

In the source, the proof of Theorem 2.6 occupies the rest of Section 2.3 and rests on Lemma 2.7 and Lemma 2.8: the modulus moves each wavelet band towards lower frequencies, so the energy of the paths of length $k$ decays, and the low-pass window captures the limit.

## Remarks

- The source writes the signal as `f`, the path as `p`, the window as `\phi` and the scattering coefficient as `S`; the statement translates them to $x$, $q$, $g$ and $\Phi$.
- The theorem states the preservation of the norm of the whole family of coefficients, $\lVert\Phi_Jx\rVert=\lVert x\rVert$, and the vanishing of the energy of the deepest layer. The two are equivalent by equation (33) of the source.
- The source's discussion after Theorem 2.6 says that the theorem requires a unitary wavelet transform; that is the condition of [[Unitary scattering wavelet filter bank]].
- The decay in $k$ is a statement about the limit, not a rate. The source reports in Section III-A of [[bruna2013invariant]] that for natural images the energy falls exponentially in practice; that is an observation, not part of this theorem.
