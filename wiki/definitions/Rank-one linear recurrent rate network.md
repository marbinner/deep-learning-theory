---
type: definition
kind: object
axis: architecture
summary: A linear recurrent network in continuous time whose recurrent matrix is the outer product of two trained vectors, with one input and one output.
source: "[[ger2026learning]]"
locator: "Section 3, Eq. (4)"
models: ["[[Linear recurrent networks]]"]
review: draft
---

A **rank-one linear recurrent rate network** has $m$ neurons with state $h(\tau) \in \mathbb{R}^m$, a scalar input $x(\tau)$ and a scalar output $\hat y(\tau)$ during an episode $0 \le \tau \le T$, with

$$\frac{\mathrm{d} h(\tau)}{\mathrm{d}\tau} = -h(\tau) + \frac{1}{m} \, u v^\top h(\tau) + a \, x(\tau), \qquad h(0) = 0, \qquad \hat y(\tau) = \frac{1}{m} \, r^\top h(\tau) .$$

The trained parameters are the four vectors $a, u, v, r \in \mathbb{R}^m$: the input weights, the two factors of the recurrent matrix, and the output weights.

```quote
In this case, the dynamics of Eq. (1) simplify to

$$\dot{\bm{h}}(t)=-\bm{h}(t)+\frac{1}{N}\bm{u}\bm{v}^{\top}\bm{h}(t)+\bm{m}x(t)$$ (4)

where $\bm{u},\bm{v}\in\mathbb{R}^{N}$ define the rank-1 recurrent connectivity. The trainable parameters are four vectors in $\mathbb{R}^{N}$, $\bm{\theta}=\{\bm{m},\bm{u},\bm{v},\bm{z}\}$, corresponding to the input, left and right recurrent, and readout vectors.
```

> [!notation]
> - $\tau$ — the time within an episode, from $0$ to $T$. It is not the training time $t$.
> - $T$ — the length of an episode.
> - $h(\tau)$ — the state of the $m$ neurons at time $\tau$ of an episode.
> - $a$ — the vector of input weights.
> - $u$ — the left factor of the recurrent matrix $u v^\top / m$.
> - $v$ — the right factor of the recurrent matrix $u v^\top / m$.
> - $r$ — the vector of output weights.

## Remarks

- It is the continuous-time counterpart of a [[linear recurrent network (definition)|linear recurrent network]] with a recurrent matrix of rank one. The state stays in the span of $a$ and $u$, so the network acts as a system of two variables.
- The source writes the number of neurons `N`, the input weights `m` and the output weights `z`.
