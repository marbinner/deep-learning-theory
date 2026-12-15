---
type: assumption
summary: The initial generator and discriminator parameters lie sufficiently close to the equilibrium point for the local convergence of Theorem 4.1.
axis: initialization
source: "[[mescheder2018which]]"
locator: "Theorem 4.1"
review: draft
---

The initial pair of generator and discriminator parameters lies in a neighborhood of the equilibrium point at which Theorem 4.1 holds.

```quote
Theorem 4.1 shows that GAN training with our gradient penalties is convergent
when initialized sufficiently close to the equilibrium point. While this does not show that the
method is globally convergent, it at least shows that near the equilibrium the method is
well-behaved.
```

## Remarks

- The theorem and its discussion describe local convergence near the equilibrium point; the source explicitly does not claim global convergence.
