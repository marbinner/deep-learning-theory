---
type: definition
kind: object
summary: The Stieltjes transform of a measure on the real line, a function of the spectral parameter in the upper half plane from which the measure can be recovered.
source: "[[ledoit2009eigenvectors]]"
locator: "Section 1.1"
frameworks: ["[[Deterministic equivalents]]", "[[Random matrix theory]]"]
review: draft
---

Let $\mu$ be a finite measure on $\mathbb{R}$, or a nondecreasing function regarded as a distribution function. Its **Stieltjes transform** is the function

$$\mathcal{S}_\mu(z) = \int_{-\infty}^{\infty} \frac{1}{u - z} \, \mathrm{d}\mu(u), \qquad z \in \mathbb{C}^{+},$$

where $\mathbb{C}^{+}$ is the complex upper half plane. The transform is analytic on $\mathbb{C}^{+}$ and determines the measure by an inversion formula; in random matrix theory it is evaluated at complex arguments off the spectrum, where it is the normalized trace of a resolvent of a symmetric matrix.

```quote
We recall that the Stieltjes transform of a nondecreasing function $G$ is defined by $m_{G}(z)=\int_{-\infty}^{+\infty}(\lambda-z)^{-1}dG(\lambda)$ for all $z$ in ${\mathbb{C}}^{+}$, where $\mathbb{C}^{+}=\{z\in\mathbb{C},\,{\sf Im}(z)>0\}.$
```

> [!notation]
> - $\mu$ — a finite measure on the real line, or its distribution function.
> - $u$ — the variable of integration over the support of the measure.
> - $\mathcal{S}_\mu(z)$ — the Stieltjes transform of $\mu$; the source writes the transform of a distribution function.
> - $z$ — the complex spectral parameter in the upper half plane.
> - $\mathbb{C}^{+}$ — the complex upper half plane.

## Remarks

- The source defines the transform for a nondecreasing function with the kernel of the difference between the integration variable and the spectral parameter; this note writes the measure $\mu$ and the integration variable $u$ to avoid using $\lambda$, which the wiki reserves for a ridge penalty.
- The inversion formula recovers the measure from the boundary values of the transform on the real axis; for the empirical spectral distribution of a symmetric matrix, the transform is the normalized trace of the resolvent.
