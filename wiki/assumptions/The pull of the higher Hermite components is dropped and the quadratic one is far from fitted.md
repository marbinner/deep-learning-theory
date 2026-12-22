---
type: assumption
summary: "In the equations of an infinitely wide two-layer network the Hermite components above degree two are left out, and the quadratic one pulls as if the network had learned none of it."
axis: regime
source: "[[gerbelot2026singular]]"
locator: "Eqs. (3.11) and (3.12), Section 3.2"
review: draft
---

The equations for the output weights $a$ and the overlaps $s$ of an infinitely wide two-layer network are replaced by simpler ones. Write $\langle \cdot \rangle$ for the average over the units. The components of degree three and more are dropped. In the quadratic component the part that the network has learned is dropped from the residual, and in the equation for $s$ so is the factor $1 - s^2$ of the sphere:

$$\frac{\mathrm{d}a}{\mathrm{d}t} = \frac1\varepsilon \Bigl[ c_0 \bigl( q_0 - c_0 \langle a \rangle \bigr) + c_1 s \bigl( q_1 - c_1 \langle a s \rangle \bigr) + c_2 q_2 s^2 \Bigr] , \qquad \frac{\mathrm{d}s}{\mathrm{d}t} = a \, c_1 \bigl( q_1 - c_1 \langle a s \rangle \bigr) + 2 c_2 q_2 \, a s .$$

```quote
In the remainder of this section, we will focus on the following simplification of the dynamical system (2.8)-(2.9): [...] We now turn to the learning process of the quadratic part of $\varphi$, namely the coefficient $\varphi_{2}$.
```

> [!notation]
> - $a$ — the output weight of a unit.
> - $s$ — the overlap of a unit with the target direction.
> - $c_k$ — the Hermite coefficient of degree $k$ of the activation.
> - $q$ — the link function of the target; $q_k$ is its Hermite coefficient of degree $k$.
> - $\varepsilon$ — the ratio of the training speed of the first layer to that of the second.
