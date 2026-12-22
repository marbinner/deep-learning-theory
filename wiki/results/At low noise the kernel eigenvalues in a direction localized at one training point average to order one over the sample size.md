---
type: result
summary: For a kernel of the distance and noise far below the distance between training points, the kernel modes in a direction localized at one training point have eigenvalues of order one over n on average, so some take a time at least of order n.
rigor: proved
kind: proposition
provenance: published
source: "[[favero2025bigger]]"
locator: "Appendix G.2, Proposition 2; Section 4, Proposition 1 (informal)"
assumes: ["[[Isotropic kernel with a power-law expansion at zero distance]]", "[[Noise far below the distance between training points]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Zero output at initialization]]"]
independent-of: [target]
architectures: ["[[Diffusion models]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]", "[[Spectral bias]]"]
review: draft
---

Take $n$ distinct training points with [[Noise far below the distance between training points|noise of standard deviation $\sigma$ far below their distances]], and an [[Isotropic kernel with a power-law expansion at zero distance|isotropic kernel $K$ whose expansion at zero distance has the exponent $a$]]. For a training point $x_i$ and a unit vector $u \in \mathbb{R}^d$, consider the function

$$\psi_{i,u}(x) = u^\top (x - x_i)\; \chi\bigl(\lVert x - x_i \rVert / \sigma\bigr) ,$$

where $\chi \ge 0$ is a fixed smooth cutoff that is positive near zero and vanishes outside a bounded interval. It is close to linear near $x_i$ and zero away from it. This is the shape that the score of the noised training set has near $x_i$. Draw $x$ and $x'$ independently from the noised inputs $\hat{\mathcal{D}}_\sigma$. Then

$$\bar\zeta_{i,u} := \frac{\mathbb{E}\bigl[\psi_{i,u}(x)\, K(x, x')\, \psi_{i,u}(x')\bigr]}{\mathbb{E}\bigl[\psi_{i,u}(x)^2\bigr]} = C\, \frac{\sigma^{a}}{n} + O\Bigl(\frac{\sigma^{a + \delta}}{n}\Bigr) + O\bigl(\mathrm{e}^{-c/\sigma^2}\bigr) ,$$

with a constant $C > 0$ that depends on the kernel, on $d$ and on $\chi$, and a constant $c > 0$ that depends on the training points.

The number $\bar\zeta_{i,u}$ is an average of the eigenvalues of the kernel operator under $\hat{\mathcal{D}}_\sigma$, weighted by how much of $\psi_{i,u}$ lies along each eigenfunction. Let the kernel method learn one coordinate of the score by gradient flow from zero. An eigenfunction with eigenvalue $\zeta$ is then learned at a time of order $1/\zeta$. The slowest eigenfunction that $\psi_{i,u}$ contains is therefore learned no faster than at a time of order $1/\bar\zeta_{i,u}$, which is of order $n/\sigma^{a}$.

> [!notation]
> - $u$ — a unit vector in $\mathbb{R}^d$.
> - $\psi_{i,u}$ — the test function localized at the training point $x_i$, close to linear in the direction $u$ near it.
> - $\chi$ — a smooth cutoff function of the distance, zero beyond a fixed multiple of $\sigma$, chosen so that $C$ is positive.
> - $\zeta$ — an eigenvalue of the kernel operator under the distribution of the noised inputs.
> - $\bar\zeta_{i,u}$ — the average of these eigenvalues in the direction $\psi_{i,u}$: its Rayleigh quotient.
> - $C$ — the constant of the leading term.
> - $c$ — a positive constant that depends on the training points.

```quote
Fix a configuration of pairwise distinct training points $x_{1},\dots,x_{P}$, and assume the low-noise separated regime $\sigma\ll\Delta$. Then, for every $i\in[P]$ and every unit vector $u\in\mathbb{S}^{d-1}$, [...] In particular, at fixed low noise $\sigma$, the leading dependence on the dataset size is $P^{-1}$.
[...]
The quantity $\tau_{\mathrm{loc}}^{(i,u)}$ is a lower bound on the slowest eigen-timescale present in that localized direction, and more generally a variational proxy for the corresponding learning time.
```

## Proof

In the source, Appendix G.2. The noised inputs are a mixture of $n$ Gaussians of weight $1/n$. Only the component at $x_i$ overlaps with $\psi_{i,u}$, up to exponentially small terms. The denominator then carries one factor $1/n$ and the numerator two, which leaves $1/n$. The function $\psi_{i,u}$ is odd around $x_i$, so the constant term of the kernel drops out of the numerator. What remains is the first term that depends on the distance, and it gives the power $\sigma^{a}$.

## Remarks

- **What is learned.** The kernel is fixed, so there are no features to learn. The training set is fixed and the noise is averaged. The statement on time is about each eigenfunction, at any training time and at one noise level.
- The bound is on the slowest part of the localized direction. It does not say that no part of it is learned earlier. The source calls $1/\bar\zeta_{i,u}$ a proxy for the learning time and says that it suggests a copying time proportional to $n$. There is no theorem on generated samples.
- The source argues, and does not prove, that the eigenvalues that carry the score of the data distribution do not depend on $n$, because the empirical kernel operator is close to that of the data (Section 4). With the proposition this gives an interval between learning and copying that grows with $n$.
- The exponent $a$ says how the time depends on the noise. It is 1 for the neural tangent kernel of a ReLU network and 2 for random features (Section 4).
- The source checks the reading as a time by simulation. A network of width 8,192 with one hidden layer learns the score of Gaussian points in 64 dimensions. The time at which training and test loss separate grows in proportion to $n$ and to $1/\sigma$. This holds with an initialization for which the features stay fixed and with one for which they are learned, and the batch size does not matter (Appendix G.4, Figures 15 to 17).
- The source says that the result extends to all isotropic kernels what [[A random features denoiser learns the data distribution at a time of order one and overfits its sample at a time of order n over d]] finds for random features. The two are not nested as stated: that one has $n$ in proportion to $d$ and the whole spectrum, and this one has a fixed dimension, a low noise and one average.
