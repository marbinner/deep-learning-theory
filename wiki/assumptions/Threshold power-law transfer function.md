---
type: assumption
summary: The transfer function is zero below threshold and a power of the field above it, with a positive exponent.
axis: architecture
source: "[[kadmon2015transition]]"
locator: "Section V, Eq. (33)"
review: draft
---

Each unit's transfer function is a threshold power law,

$$
\varphi(v) = [v]_+^{\nu}, \qquad \nu > 0,
$$

where $[v]_+ = \max(v,0)$. The exponent $\nu$ sets how sharply the firing rate rises above threshold: $\nu=1$ is the threshold-linear function, and smaller $\nu$ is a sharper rise near zero.

> [!notation]
> - $v$ — the input to the transfer function.
> - $\nu$ — the exponent of the threshold power law.

```quote
The system is further
simplified by assuming a transfer function of a threshold- power law
form [33, 34],

$$\phi(x)=[x]_{+}^{\nu},\;\nu>0,$$

(33)

where $[x]_{+}=\max(x,0)$. For reasons explained below, we will see
that the this monomial form is general enough when one studies the
properties of the chaotic instability in networks with continuous
threshold transfer functions.
```

## Remarks

- The source writes the transfer function as `\phi`; this page writes $\varphi$.
- The source uses the monomial form because it captures the behaviour of any continuous threshold function near threshold (Section V).
