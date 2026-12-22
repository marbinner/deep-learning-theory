---
type: assumption
summary: The input dimension tends to infinity and the number of steps, each on one fresh example, is a fixed multiple of it.
axis: regime
source: "[[wang2017scaling]]"
locator: "Section II-B, Eq. (14)"
implies: ["[[Dimension tending to infinity]]"]
review: draft
---

The input dimension $d$ tends to infinity. After $\lfloor \tau d \rfloor$ steps, each on one fresh example, training is at the rescaled time $\tau$, and statements are about $\tau$ in a bounded interval.

```quote
To establish the scaling limit of $\mu_{k}^{n}$, we first embed the discrete-time sequence in continuous-time by defining

$$\mu_{t}^{n}\overset{\text{def}}{=}\mu_{\lfloor nt\rfloor}^{n},$$
```

> [!notation]
> - $\tau$ — the number of steps divided by the input dimension.

## Remarks

- The number of examples seen is the number of steps, so it too is a fixed multiple of $d$.
- Nothing is said about a number of steps that grows faster than $d$.
