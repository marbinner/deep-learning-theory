---
type: definition
kind: quantity
summary: The number of layers over which the distance of the correlation between two inputs to its fixed point shrinks by a factor e, the inverse of its asymptotic decay rate.
source: "[[schoenholz2017deep]]"
locator: "Section 3, before Eq. (6)"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Wide hidden layers]]", "[[Bounded activation]]", "[[Asymptotic depth]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let a network have [[Gaussian initialization of a fully connected network|Gaussian weights and biases]] in the [[wide hidden layers|limit of large width]], with a [[bounded activation]] $\varphi$. Let $c_l$ be the correlation between the pre-activations of two inputs in layer $l$, and let $c^\star$ be the correlation to which it converges with depth. At [[asymptotic depth]] the distance to the fixed point decays exponentially, and the **correlation depth scale** $\xi_c$ is the inverse of its rate,

$$\xi_c^{-1} = -\log \lim_{l \to \infty} \frac{\lvert c_{l+1} - c^\star \rvert}{\lvert c_l - c^\star \rvert}.$$

It is the number of layers over which the distance to the fixed correlation shrinks by a factor $\mathrm{e}$, and so the depth over which information carried by the correlation between two inputs survives.

> [!notation]
> - $c_l$ — the correlation between the pre-activations of two inputs in layer $l$.
> - $c^\star$ — the correlation to which $c_l$ converges with depth.
> - $\xi_c$ — the correlation depth scale: the number of layers over which the distance to the fixed correlation shrinks by a factor $\mathrm{e}$.

```quote
We therefore anticipate that asymptotically $|q^{l}_{aa}-q^{*}|\sim e^{-l/\xi_{q}}$ and $|c^{l}_{ab}-c^{*}|\sim e^{-l/\xi_{c}}$ for sufficiently large $l$. Here, $\xi_{q}$ and $\xi_{c}$ define depth-scales over which information may propagate about the magnitude of a single input and the correlation between two inputs respectively.
```

## Remarks

- The source's symbol for the correlation in layer $l$ is `c^l_{ab}` and for its fixed point `c^*`; this note writes $c_l$ and $c^\star$, and the source's `\xi_c` is kept.
- The depth scale is infinite where the ratio tends to one, which is the edge of chaos: the exponential rate of the approach vanishes there. That is the subject of [[The correlation depth scale diverges at the edge of chaos]].
- The source also defines the analogous depth scale for the variance of one input, Eq. (7), and notes that it stays finite at the transition for a hyperbolic tangent network (Section 3).
