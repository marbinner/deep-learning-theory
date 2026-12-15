---
type: assumption
summary: The initial generator and discriminator parameters lie in a sufficiently small neighborhood of the Dirac-GAN equilibrium.
axis: initialization
source: "[[mescheder2018which]]"
locator: "Lemma 3.3"
review: draft
---

For the local convergence statement of Lemma 3.3, the initial pair of generator and discriminator parameters lies in a sufficiently small neighborhood of the Dirac-GAN equilibrium at the origin.

```quote
In particular, for $\gamma>0$ all eigenvalues
have negative real part.
Hence, simultaneous and alternating gradient descent are both locally convergent
for small enough learning rates.
```

## Remarks

- The source states local convergence from the sign of the eigenvalues of the Jacobian at the equilibrium; the statement applies to initializations sufficiently close to the equilibrium, not to arbitrary initial parameters.
