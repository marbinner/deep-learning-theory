---
type: definition
kind: quantity
summary: The expected squared derivative gain of one layer at the fixed-point variance, whose value one separates the ordered and chaotic phases.
source: "[[poole2016exponential]]"
locator: "Section 3, Eq. (7)"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Wide hidden layers]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let a network have [[Gaussian initialization of a fully connected network|Gaussian weights and biases]] in the [[wide hidden layers|limit of large width]], with a nonlinearity $\varphi$ whose variance recursion has a fixed point $q^\star$; $q^\star$ is the variance that the pre-activations of one input approach with depth. The **stretch factor** is

$$\chi_1 = \sigma_w^2 \int \frac{1}{\sqrt{2\pi}} \mathrm{e}^{-\zeta^2/2} \bigl[\varphi'\bigl(\sqrt{q^\star} \zeta\bigr)\bigr]^2 \, \mathrm{d}\zeta,$$

the expected squared derivative of one layer at that variance, averaged over a standard normal variable $\zeta$. It is the slope of the map of the correlation between two inputs at complete correlation, so a small perturbation of the input is multiplied across one layer, in squared norm, by $\chi_1$ on average.

> [!notation]
> - $q^\star$ — the variance that the pre-activations of one input approach with depth.
> - $\zeta$ — a standard normal variable.
> - $\chi_1$ — the stretch factor: the expected squared derivative gain of one layer at the fixed-point variance.

```quote
However, the stability of this fixed point depends on the slope of the map at $1$, which is [...] Thus we can intuitively understand $\chi_{1}$ as a multiplicative stretch factor. This intuition can be made precise by considering the Jacobian [...] Thus $\chi_{1}$ directly reflects the typical multiplicative growth or shrinkage of a random perturbation across one layer.
```

## Remarks

- The source writes the integral with the standard Gaussian measure `\mathcal{D}z`; this note writes the density out, because $\mathcal{D}$ is the wiki's symbol for the distribution of the data.
- The factor is the squared gain of one layer, not a Lyapunov exponent. The source says the logarithm of $\chi_1$ is related to the Lyapunov exponent, and calls the finite-depth dynamics a form of transient chaos ([[poole2016exponential]], Section 3).
- The same quantity is introduced in [[schoenholz2017deep]] as Eq. (5), with the same definition.
- The paper's condition on the nonlinearity is that the variance recursion have a fixed point; for a monotonic nonlinearity the source shows that the length map is monotonically increasing and concave, so its fixed points are its intersections with the identity ([[poole2016exponential]], Section 2).
- The derivation uses the derivative of the activation and the derivative of the correlation map, so the activation is also assumed differentiable where the integrals are taken; the source does not state this separately (Section 3).
