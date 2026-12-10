---
type: result
summary: For a dot-product kernel on the unit sphere, at a sample size that is a fixed power of the input dimension, the modes of lower degree are learned first and the higher modes wait.
rigor: heuristic
provenance: published
source: "[[bordelon2020spectrum]]"
locator: "Eq. (30) and SI Section 9"
assumes: ["[[Inputs uniform on the unit sphere]]", "[[Kernel ridge regression (definition)]]", "[[Exact minimizer of the training objective]]", "[[Sample size a power of the input dimension]]"]
independent-of: [initialization]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel regression learning curves]]"]
review: draft
---

Let the inputs be drawn uniformly on the unit sphere $\mathbb{S}^{d-1}$ and let the kernel be a dot-product kernel, $K(x, x') = \kappa(x^\top x')$, with a monotonically decaying spectrum. Its eigenfunctions are the spherical harmonics, and the eigenvalue $\mu_k$ of degree $k$ is shared by the harmonics of that degree, whose number the source writes `N(d,k)` and which this note does not need a symbol for. Let the fit be the [[Kernel ridge regression (definition)|kernel ridge regression]] fit with the [[exact minimizer of the training objective|exact minimizer]], with penalty $\lambda \ge 0$, and let the sample size be $n = c\, d^{s}$ as in [[Sample size a power of the input dimension]], with $c > 0$ fixed. Write $E_{\mathrm{km}}$ for the error of the mode of degree $k$ and order $m$. Then, in the limit $d \to \infty$, for large $c$,

$$\frac{E_{\mathrm{km}}(c)}{E_{\mathrm{km}}(0)} \approx \begin{cases} 1, & k > s \\ \mathrm{const.}/c^2, & k = s \\ 0, & k < s \end{cases}$$

with the constant given in SI Section 9 of the source: modes of degree below $s$ are perfectly learned, modes of degree $s$ are being learned at an asymptotic $1/c^2$ rate, and modes above $s$ are not learned. The lower modes are learned earlier as the sample grows, because a higher mode stays stationary until the sample reaches the degeneracy of that mode.

```quote
In this setting, the kernel eigenfunctions are spherical harmonics $\{Y_{km}\}$ (Bietti & Mairal, 2019; Efthimiou & Frye, 2014), and the Mercer decomposition is given by [...] Rotation invariance renders the eigenspectrum degenerate since each of the $N(d,k)$ modes of frequency $k$ share the same eigenvalue $\lambda_{k}$. [...] If we take $p=\alpha d^{\ell}$ for some integer degree $\ell$, then $E_{km}$ exhibits three distinct learning stages. Leaving the details to SI Section 9, we find that in this limit, for large $\alpha$: [...] In other words, $k<l$ modes are perfectly learned, $k=l$ are being learned with an asymptotic $1/\alpha^{2}$ rate, and $k>l$ are not learned. [...] This simple calculation demonstrates that the lower modes are learned earlier with increasing sample complexity since the higher modes stays stationary until $p$ reaches to the degeneracy of that mode.
```

> [!notation]
> - $E_{\mathrm{km}}$ — the normalized error of the kernel eigenmode with eigenvalue $\mu_\rho$ of degree $k$ and order $m$, divided by the target's power in it.
> - $\kappa$ — the profile of the dot-product kernel, $K(x, x') = \kappa(x^\top x')$.
> - $\mu_k$ — the $\rho$-th eigenvalue of the kernel integral operator with respect to the distribution of the inputs, in the Mercer decomposition of the kernel; the source writes it as a symbol of its own.
> - $\rho$ — the index of the modes of the kernel, ordered by decreasing eigenvalue.

## Derivation

In the source, SI Section 9: the degeneracy of degree $k$ grows as $d^k / k!$ and the eigenvalues scale as its reciprocal, so at $n = c\, d^{s}$ the degrees below $s$ have many samples per mode and are learned, the degree $s$ has samples per mode of order one and decays as $1/c^2$, and the degrees above $s$ have few samples per mode and are stationary.

## Remarks

- In this note the eigenmodes are labelled by the pairs of degree $k$ and order $m$, which the source writes as an index pair $(k,m)$ replacing the eigenfunction index of [[The typical generalization error of kernel regression has a closed form]].
- The source writes the sample size with a lowercase letter, the exponent with a Greek letter, the eigenvalues as a Greek letter with a subscript and the error as `E_{km}`; this note writes $n$, $c$, $s$ and $\mu_k$, because the Greek letter names the sample-over-mode ratio on this page, $\lambda$ is the ridge penalty in this wiki's notation and the power of the dimension is `\ell`, the loss in this wiki's notation ([[Notation for losses and risks]]). The degree keeps its name $k$ and the error is written with upright subscripts, $E_{\mathrm{km}}$.
- The result is stated for the per-mode error of the approximation of [[bordelon2020spectrum]] (Proposition 3 of that paper), which its replica calculation reproduces; it is an asymptotic statement in $d$.
- The same stages appear in [[canatar2021spectral]] for rotationally invariant kernels on spherically symmetric data, as one band-limited learning stage per degeneracy, each with an effective noise and an effective ridge parameter (Eq. (9) of that paper); the peaks of [[Kernel regression with a white band-limited spectrum has a double descent peak with noise]] occur at the degeneracies of the stages.
- The correspondence between gradient flow on an infinitely wide network and ridgeless kernel regression with the neural tangent kernel (Section 3.2 of [[bordelon2020spectrum]]; Results, dot-product section of [[canatar2021spectral]]) extends the stages to infinitely wide networks, whose learning curves take the same form with the neural tangent kernel's eigenvalues and no penalty.