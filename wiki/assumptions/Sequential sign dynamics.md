---
type: assumption
summary: The state of every unit is updated to the sign of the field from the other units through the Hebbian coupling matrix built from the stored example patterns.
axis: algorithm
models: ["[[Hopfield network]]"]
source: "[[stojnic2026capacity]]"
locator: "Section 2, Eqs. (3) and (4)"
review: draft
---

The network follows the source's **Hopfield sequential sign dynamics**,

$$s_i(\tau+1) = \operatorname{sign}\!\left(\sum_{j \ne i} J_{ij} s_j(\tau)\right),$$

where $s_i(\tau) \in \{-1, +1\}$ is the state of unit $i$ at time $\tau$ and $J_{ij}$ is the entry in row $i$ and column $j$ of the coupling matrix built from the stored example patterns; the update sum omits the diagonal term $j=i$, as in Eq. (4).

> [!notation]
> - $N$ — the number of neurons of the network, and the length of each pattern.
> - $\tau$ — the discrete time step of the dynamics.
> - $s_i(\tau)$ — the state of unit $i$ at time $\tau$.
> - $J_{ij}$ — the coupling from unit $j$ to unit $i$; the source writes it `\mathcal{G}_{ij}`.
> - $\operatorname{sign}$ — the sign function: $+1$ on a positive argument and $-1$ on a negative one; the source uses `sign`.

```quote
$\displaystyle{\mathcal{G}}\triangleq\sum_{i=1}^{m}\sum_{k=1}^{M}\bar{{\bf g}}^{(i,k)}\left(\bar{{\bf g}}^{(i,k)}\right)^{T},$

(3)

and consider the following Hopfield sequential dynamics

$\displaystyle\bar{{\bf x}}_{i}(t+1)=\mbox{sign}\left(\sum_{j=1,j\neq i}^{n}{\mathcal{G}}_{i,j}\bar{{\bf x}}_{j}(t)\right).$

(4)

Here and throughout the paper, we adopt notational convention that ${\mathcal{G}}_{i,j}$ stands for the $ij$-th component of ${\mathcal{G}}$ and ${\mathcal{G}}_{i,:}$ is the $i$-th row of ${\mathcal{G}}$.
```

## Remarks

- The source builds `\mathcal{G}` from the example patterns of [[Archetype-example correlated binary patterns]], Eq. (3) of the source; we write the coupling as $J_{ij}$, the state as $s_i(\tau)$, the discrete time as $\tau$, and the number of units as $N$ to follow the wiki's Hopfield notation.
- The source derives a local energy objective `-\mathbf{x}^\top \mathcal{G} \mathbf{x}` whose local minima are the fixed points of this dynamics (Eqs. (5) to (8) of the source).
