---
type: assumption
axis: architecture
summary: "The wavelet family is admissible for scattering: the weighted sum of the squared Fourier moduli of its filters is bounded below on every annulus."
source: "[[mallat2012group]]"
locator: "Theorem 2.6, condition (30)"
review: draft
---

The **wavelet family** is admissible for scattering when it is obtained by dilating and rotating one band-pass filter and, on every annulus of non-zero frequencies, the sum of their squared Fourier moduli, weighted by the low-pass window, is bounded below by a positive constant that does not depend on the annulus. The precise condition is (30) of the source, quoted below. It is one of the two conditions that make the scattering transform preserve the signal energy; the other is the Littlewood–Paley equality of [[Unitary scattering wavelet filter bank]], which makes the wavelet transform unitary.

```quote
A scattering wavelet $\psi$ is said to be admissible if there exists $\eta\in{\mathbb{R}}^{d}$ and $\rho\geq 0$, with $|\hat{\rho}(\omega)|\leq|\hat{\phi}(2\omega)|$ and $\hat{\rho}(0)=1$, such that the function $$\hat{\Psi}(\omega)=|\hat{\rho}(\omega-\eta)|^{2}-\sum_{k=1}^{+\infty}k\,\Big(1-|\hat{\rho}(2^{-k}(\omega-\eta))|^{2}\Big)~$$

(29)

satisfies

$$\alpha=\inf_{1\leq|\omega|\leq 2}\sum_{j=-\infty}^{+\infty}\sum_{r\in{G}}\hat{\Psi}(2^{-j}r^{-1}\omega)\,|\hat{\psi}(2^{-j}r^{-1}\omega)|^{2}>0~.$$

(30)
```

## Remarks

- The source's window is written `\phi` and its wavelet `\psi`; the condition is stated for a rotation group and dyadic scales.
- A Morlet wavelet with the Gaussian window of the source satisfies the condition of equation (8) of [[bruna2013invariant]] with a tolerance of 0.25, which is a Littlewood–Paley condition of the same kind. The theorem notes that the wiki takes from [[mallat2012group]] use the condition above, not equation (8).
