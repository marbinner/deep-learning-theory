---
type: assumption
axis: architecture
summary: "The wavelet family satisfies the Littlewood–Paley equality, so that the wavelet transform is unitary and preserves the signal norm."
source: "[[mallat2012group]]"
locator: "Proposition 2.1, condition (9)"
review: draft
---

The **wavelet family** satisfies the Littlewood–Paley equality of the source when the squared Fourier moduli of its dilated and rotated filters, multiplied by a constant that is one for complex signals and one half for real signals, sum to one at every frequency, with the low-pass window completing the sum. The source states this as the condition for the wavelet transform to be unitary (Proposition 2.1), and its discussion after Theorem 2.6 says that the energy theorem requires a unitary wavelet transform in addition to an admissible wavelet.

```quote
For any $J\in{\mathbb{Z}}$ or $J=\infty$, $W_{J}$ is unitary in the spaces of real-valued or complex-valued functions in ${\bf L}^{2}({{\mathbb{R}}}^{d})$ if and only if for almost all $\omega\in{\mathbb{R}}^{d}$ $$\beta\sum_{j=-\infty}^{\infty}\sum_{r\in{G}}|\hat{\psi}(2^{-j}r^{-1}\omega)|^{2}=1~~\mbox{and}~~|\hat{\phi}(\omega)|^{2}=\beta\sum_{j=-\infty}^{0}\sum_{r\in{G}}|\hat{\psi}(2^{-j}r^{-1}\omega)|^{2}~,$$ (9) where $\beta=1$ for complex functions and $\beta=1/2$ for real functions.
```

## Remarks

- The source writes the window as `\phi`, the wavelet as `\psi` and the constant as `\beta`; the condition is for a rotation group and dyadic scales.
- The equality is separate from the admissibility condition (30) of [[Admissible scattering wavelet]]. The source's discussion after Theorem 2.6 lists both: a unitary wavelet transform and an admissible wavelet with the lower bound (30).
