---
type: result
summary: The Fourier transform of a ReLU network decays as a power of the frequency, at least as fast as the inverse of the frequency raised to the input dimension plus one in almost every direction.
rigor: proved
kind: theorem
provenance: published
source: "[[rahaman2019spectral]]"
locator: "Theorem 1 and Section 2.2"
uses: ["[[Frequency of a function]]"]
review: draft
---

A ReLU network with a $d$-dimensional input and one output is a continuous piecewise-linear function, and its Fourier transform $\tilde f(\omega)$ is a sum of terms in powers of the frequency,

$$\tilde f(\omega)=\sum_{n=0}^{d}\frac{C_{n}(\omega)\,\mathbf{1}\{H_{n}\}(\omega)}{\lVert\omega\rVert^{n+1}},$$

each term carrying the indicator of a set of directions. The spectral decay is highly anisotropic in large dimensions: in almost every direction of $\mathbb{R}^d$ it is $O(\lVert\omega\rVert^{-d-1})$, but it can be as slow as $O(\lVert\omega\rVert^{-2})$ in the specific directions orthogonal to the $(d-1)$-dimensional faces that bound the linear regions. The numerator is bounded by the number of linear regions times the Lipschitz constant of the network; the bound on the Lipschitz constant grows exponentially in depth and polynomially in width, and the bounds that other authors obtain for the number of linear regions show the same scaling.

```quote
The Fourier components of the ReLU network $f_{\theta}$ with parameters $\theta$ is given by the rational function:

$$\tilde{f}_{\theta}(\mathbf{k})=\sum_{n=0}^{d}\frac{C_{n}(\theta,\mathbf{k})1_{H^{\theta}_{n}}(\mathbf{k})}{k^{n+1}}$$

where $H^{\theta}_{n}$ is the union of $n$-dimensional subspaces that are orthogonal to some $n$-codimensional faces of some polytope $P_{\epsilon}$ and $C_{n}(\cdot,\theta):\mathbb{R}^{d}\rightarrow\mathbb{C}$ is
$\Theta(1)\,(k\rightarrow\infty)$. [...] Second, the numerator in Eqn 6 is bounded by $N_{f}L_{f}$ (cf. Appendix C.3), where $N_{f}$ is the number of linear regions and $L_{f}=\max_{\epsilon}\|W_{\epsilon}\|$ is the Lipschitz constant of the network. [...] This makes the bound on $L_{f}$ scale exponentially in depth and polynomial in width. As for the number $N_{f}$ of linear regions, Montufar et al. (2014) and Raghu et al. (2016) obtain tight bounds that exhibit the same scaling behaviour (Raghu et al., 2016, Theorem 1). [...] In almost all directions of $\mathbb{R}^{d}$, we have a $k^{-d-1}$ decay. However, the decay can be as slow as $k^{-2}$ in specific directions
```

> [!notation]
> - $C_n(\omega)$ — the numerator of the transform at the frequency $\omega$ in the terms of index $n$; the source writes it as `C_n` with the parameters and the frequency as arguments.
> - $H_{\mathrm{n}}$ — the set of directions in which the terms of index $n$ are supported: the union, over the linear regions of the network, of the subspaces orthogonal to their faces of codimension $n$; the source writes it as `H_n` indexed by the parameters.

## Proof

In the source, Theorem 1 follows from Lemmas 1 and 2. Lemma 1 expresses the transform of the piecewise-linear network through the transforms of the indicator functions of its linear regions, using Stokes' theorem; Lemma 2 expands the transform of a polytope along its faces. The two give the sum of terms with powers of the frequency and indicate which directions have the slow decay.

## Remarks

The decay rate depends on the direction, so the spectrum is anisotropic: the slow directions are those orthogonal to the faces of the linear regions. The source writes the frequency as `k` and the transform as `\tilde{f}`.