---
type: definition
kind: property
summary: A distribution on d dimensions has a thin shell when a draw from it lies within a small relative distance of the sphere of radius root d with probability tending to one as the dimension grows.
review: draft
---

A probability distribution on $\mathbb{R}^d$ has a **thin shell** when, for every $\varepsilon \in (0,1)$, the probability that a draw $u$ lies outside the shell

$$\bigl\{ u : \bigl\lvert \lVert u \rVert - \sqrt d \bigr\rvert \le \varepsilon \sqrt d \bigr\}$$

tends to zero as $d$ grows. The radius $\sqrt d$ is the scale at which a vector with independent coordinates of unit variance lives, so the shell is a statement about the typical norm, not about a particular body.

> [!notation]
> - $\varepsilon$ — a small positive number.
> - $u$ — a draw from the distribution whose shell is at issue.

## Remarks

- The property is about the mass of a distribution, or of the volume of a body under the uniform distribution, and not about its support: the outliers may reach far beyond the shell and carry almost none of the mass.
- The results below state a non-asymptotic form of it: a bound on the mass outside the shell that falls exponentially in the square root of the dimension, for one class of bodies.
- The property is not a condition on a setup: it is what the results below say holds, and it names no part of the setup.
