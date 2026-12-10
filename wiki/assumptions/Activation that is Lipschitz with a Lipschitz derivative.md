---
type: assumption
summary: The activation is bounded at the origin, Lipschitz, and has a Lipschitz derivative.
axis: architecture
source: "[[du2019gradient]]"
locator: "Condition 3.1"
review: draft
---

There is a constant $c > 0$ such that $\lvert \varphi(0) \rvert \le c$, and for all $z, z' \in \mathbb{R}$,

$$\lvert \varphi(z) - \varphi(z') \rvert \le c\, \lvert z - z' \rvert, \qquad \lvert \varphi'(z) - \varphi'(z') \rvert \le c\, \lvert z - z' \rvert.$$

The first inequality makes the activation Lipschitz; with the bound at zero it grows at most linearly, $\lvert \varphi(z) \rvert \le c\,(1 + \lvert z \rvert)$, so it is not bounded. The second is the Lipschitz condition on the derivative, which is the smoothness the stability of the training analysis uses.

```quote
There exists a constant $c>0$ such that $\left|\sigma\left(0\right)\right|\leq c$ and for any $z,z^{\prime}\in\mathbb{R}$,

$\displaystyle\left|\sigma\left(z\right)-\sigma\left(z^{\prime}\right)\right|\leq$
$\displaystyle c\left|z-z^{\prime}\right|,$

$\displaystyle\text{ and }\left|\sigma^{\prime}(z)-\sigma^{\prime}(z)\right|\leq$
$\displaystyle c\left|z-z^{\prime}\right|.$

These two conditions will be used to show the stability of the training process.
```

> [!notation]
> - $c$ — the common Lipschitz constant of the activation and of its derivative.
> - $z$ — the argument of the activation.

## Remarks

- Softplus satisfies the condition with constant one: the source's guiding example is softplus (Section 3.2), and sigmoid satisfies it too (Section 1).
- The source's second displayed inequality is printed with $\sigma'$ on both sides; read with the prime on the second argument, it is the Lipschitz condition on the derivative, which is what the proof uses.
- The condition is stronger than [[Lipschitz continuous activation]] and stronger than [[Bounded derivative of the activation]].
- The source writes the activation as `\sigma` and its constant as `c`; here the activation is $\varphi$, the wiki's symbol.
