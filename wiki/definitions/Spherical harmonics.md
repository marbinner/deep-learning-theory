---
type: definition
kind: object
summary: The harmonics on the unit sphere, the generalization of the Fourier basis to functions on a hypersphere, indexed by a frequency and a dimension.
source: "[[basri2019convergence]]"
locator: "Section 4.2"
review: draft
---

**Spherical harmonics** are the generalization of the Fourier basis to functions on the unit sphere $\mathbb{S}^d$. A function on the hypersphere is written as a linear combination of them, and because the convolution kernel of the model depends on the inner product of two inputs alone, that kernel is a linear combination of the *zonal* harmonics: one zonal harmonic for every frequency. The source writes the zonal harmonic of frequency $k$ as the Gegenbauer polynomial `P_{k,d}`, where $k$ is the frequency and $d$ the dimension of the hypersphere. The harmonics are what the eigenvectors of the kernel are when the inputs are uniform on the sphere, so a component of frequency $k$ is the analogue on the sphere of a Fourier component of frequency $k$ on the circle; the source computes the eigenvalues of the kernel for the Fourier basis of $\mathbb{S}^1$ (Section 4.1) and for the spherical harmonics of $\mathbb{S}^d$, $d \ge 2$ (Section 4.2).

```quote
Spherical harmonics provide an appropriate generalization of the Fourier basis (see [9] as a reference for the following discussion). As with the Fourier basis, we can express functions on the hypersphere as linear combinations of spherical harmonics. Since the kernel is rotationally symmetric, and therefore a function of one variable, it can be written as a linear combination of the zonal harmonics. For every frequency, there is a single zonal harmonic which is also a function of one variable. The zonal harmonic is given by the Gegenbauer polynomial, $P_{k,d}$ where $k$ denotes the frequency, and $d$ denotes the dimension of the hypersphere. [...] Consequently, we see that for uniformly distributed input, in the limit for $n\rightarrow\infty$, the eigenvectors of $H^{\infty}$ are the spherical harmonics in $\mathbb{S}^{d}$.
```

## Remarks

- The source's own words for the index $k$ vary: Section 4.2 says that in `P_{k,d}` the $k$ "denotes the frequency", Theorem 3 speaks of a harmonic "of frequency $k$", while the proof of Theorem 4 writes "an odd order harmonic of frequency $k>1$". Frequency and order name the same index here.
- This page writes the sphere as $\mathbb{S}^d$ after the source, the boundary of the unit ball of $\mathbb{R}^{d+1}$; [[Inputs uniform on the unit sphere]] says the same, and its remark records the radius-$\sqrt{d}$ convention of [[Inputs uniform on the sphere]] as another one.
