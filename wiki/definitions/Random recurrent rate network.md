---
type: definition
kind: object
summary: A network of rate units with fixed random Gaussian connections, whose local fields follow a first-order differential equation with a gain that sets the size of the connection fluctuations.
axis: [architecture, initialization]
source: "[[kadmon2015transition]]"
locator: "Section II.3, Eqs. (3) and (5)"
review: draft
---

A **random recurrent rate network** is a network of $N$ units whose local fields $h_i(t)$ obey

$$
\frac{\mathrm{d}}{\mathrm{d}t} h_i(t) = -h_i(t) + \sum_{j=1}^{N} J_{ij}\varphi\bigl(h_j(t)\bigr) + \bar g\, a(t) + \xi,
\qquad a(t) = \frac{1}{N}\sum_{j=1}^{N}\varphi\bigl(h_j(t)\bigr),
$$

where the connections $J_{ij}$ are drawn once, independently, from Gaussians with mean zero and variance $g^2/N$, and held fixed. The transfer function $\varphi$ maps a local field to a firing rate, $a(t)$ is the mean firing rate, $\bar g$ is the mean recurrent gain and $\xi$ is a constant external input, the same for every unit. The parameter $g$ is the gain of the connection fluctuations: the variance of each connection is $g^2/N$, and the input that unit $i$ receives from the other units has variance $g^2$ times the mean square activity of the population. The gain is the scale that is varied to move the network from one dynamical regime to another. The network is not trained; its dynamics are autonomous.

> [!notation]
> - $N$ — the number of units.
> - $h_i(t)$ — the local field, or synaptic current, of unit $i$ at time $t$.
> - $J_{ij}$ — the connection from unit $j$ to unit $i$.
> - $g$ — the gain: the scale of the connection fluctuations, with $\operatorname{Var} J_{ij} = g^2/N$.
> - $\bar g$ — the mean recurrent gain.
> - $a(t)$ — the mean firing rate of the population.
> - $\xi$ — the constant external input, the same for every unit.

```quote
We thus consider a general dynamics of a multiple population network with fully connected connectivity matrix with Gaussian distributed connections, $J_{kl}^{ij}=\frac{\bar{g}_{kl}}{N}+\mathcal{J}_{kl}^{ij}$,

$$\frac{d}{dt}h_{k}^{i}(t)=-h_{k}^{i}(t)+\sum_{l=1}^{P}\sum_{j=1}^{N}\mathcal{J}_{kl}^{ij}\phi\left(h_{l}^{j}(t)\right)\\
+\sum_{l=1}^{P}\bar{g}_{kl}m_{l}(t)+h_{k}^{0}$$

(3)

where

$$m_{k}(t)=\frac{1}{N}\sum_{i=1}^{N}\phi\left(h_{k}^{i}(t)\right)$$

(4)

are the mean population activities. The coefficients $\mathcal{J}_{kl}^{ij}$ are quenched Gaussian variables with zero mean and variance

$$\langle(\mathcal{J}_{kl}^{ij})^{2}\rangle=\frac{g_{kl}^{2}}{N}.$$

(5)
```

## Remarks

- The definition is the one-population case of the source's model, which has `P` populations; the statements on this page are for one population unless they say otherwise.
- The source writes `m_k(t)` for the mean population activity and `\phi` for the transfer function. This page writes $a(t)$ for the mean activity, because $m$ is the width of a layer throughout the wiki, and $\varphi$ for the transfer function.
- The source writes its zero-mean connections as `\mathcal{J}_{kl}^{ij}`; its general connection `J_{kl}^{ij} = \bar g_{kl}/N + \mathcal{J}_{kl}^{ij}` also has a mean part $\bar g_{kl}/N$, which is the term $\bar g\, a(t)$ here.
