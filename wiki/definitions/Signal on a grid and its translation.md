---
type: definition
kind: object
axis: data
summary: "A signal is a square-integrable map from the positions of a space to its channels, and translating it reads it at the positions shifted back."
source: "[[yarotsky2022universal]]"
locator: "Eq. (3.5), Section 3.2"
review: draft
---

Fix $\nu$, the number of dimensions of the space, and $c$, the number of channels at one position. A **signal** is a square-integrable map $\Xi$ from $\mathbb{R}^\nu$ to $\mathbb{R}^c$, so that $\Xi(u)$ is the vector of the $c$ channels at the position $u$. The **translation** of the signal by an offset $\gamma$, a point of $\mathbb{R}^\nu$, is the signal read at the positions shifted back by $\gamma$:

$$(Q_\gamma \Xi)(u) = \Xi(u - \gamma).$$

```quote
We interpret the modules $V,U$ as carrying now “infinitely extended” and “infinitely detailed” $d_{V}$- or $d_{U}$-component signals. [...] The group $\mathbb{R}^{\nu}$ is naturally represented on $V,U$ by

$$R_{\gamma}\mathbf{\Phi}(\theta)=\mathbf{\Phi}(\theta-\gamma),\quad\mathbf{\Phi}\in V,\quad\gamma,\theta\in\mathbb{R}^{\nu}.$$
```

> [!notation]
> - $\Xi$ — a signal: a square-integrable map from the positions of a $\nu$-dimensional space to its $c$ channels.
> - $\nu$ — the number of dimensions of the space on which a signal is defined.
> - $c$ — the number of channels of the input of a convolutional layer.
> - $Q_\gamma$ — the translation of a signal by the offset $\gamma$: it reads the signal at the positions shifted back by $\gamma$.
> - $u$ — a position of the space on which a signal is defined.
> - $\gamma$ — the displacement of one position of the grid from another: the shift of a layer's window.

## Remarks

- The signal is a map on the whole space $\mathbb{R}^\nu$, not on a finite grid, and it is square integrable. This is the setting of the continuum-limit theorems of [[yarotsky2022universal]] (Section 3.2), where the approximation is taken in the limit of infinitely fine grid spacing and of an infinitely large domain, because a finite grid and a bounded domain do not carry the full translation symmetry ([[yarotsky2022universal]], Section 3).
- The source writes its signal in bold and its channel count as `$d_V$`; `d` counts the input dimension throughout the wiki, so this note reads a signal as $\Xi$ with $c$ channels and keeps the source's own symbols in the quote above.
- The translation $Q_\gamma$ acts on the space, not on the discrete grid that a finite model sees. On a grid of spacing $\lambda$ the offsets that are symmetries of the grid are the multiples of $\lambda$, and after a pooling that subsamples the grid by a factor of two only the multiples of $2\lambda$ remain: pooling erodes the translation equivariance of the layers ([[yarotsky2022universal]], Section 3).
- A target that commutes with these translations is the condition of [[Translation-equivariant target]].