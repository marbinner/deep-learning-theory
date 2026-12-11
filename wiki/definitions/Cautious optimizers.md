---
type: definition
kind: procedure
family: optimizer
summary: "A one-line modification of any momentum-based optimizer: its update is zeroed in every coordinate where the update and the current gradient disagree in sign, and the step size is rescaled by the number of surviving coordinates."
axis: algorithm
source: "[[liang2024cautious]]"
locator: "Algorithm 1 and Section 1"
review: draft
---

**Cautious optimizers** (C-Optim) are not one optimizer but a modification of any momentum-based one: the update the optimizer proposes is applied only where it agrees in sign with the current gradient, and the step size is rescaled by the number of surviving coordinates. With $g_t$ the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], $\theta_t$ the parameters, $u_t$ the negative update direction that the base optimizer proposes for $\theta_{t-1}$ and $\eta$ the learning rate, the cautious step is

$$h_t = \mathbf{1}\{u_t \circ g_t > 0\}, \qquad \bar\eta = \eta \, \frac{p}{\lVert h_t \rVert_0 + 1}, \qquad \theta_t = \theta_{t-1} - \bar\eta \, h_t \circ u_t,$$

where $\circ$ is the entrywise product and the division and the indicator act on each coordinate. The mask $h_t$ zeroes every coordinate whose update and gradient point in opposite directions, and $\bar\eta$ rescales the step so that the magnitude lost to the mask is compensated: $p$ is the number of parameters and $\lVert h_t \rVert_0$ the number of coordinates that the mask keeps. Applied to [[AdamW]], whose $u_t$ is its bias-corrected first-moment step divided by the square root of its bias-corrected second moment plus a damping constant $e$, this is Cautious AdamW (C-AdamW); applied to [[Lion]], whose $u_t$ is the sign of its interpolation, it is Cautious Lion (C-Lion). The source applies it to any momentum-based optimizer and shows, for masks satisfying $x \, \psi(x) \geq \max(x, 0)$ where $\psi$ is its mask map (Section 1), or for the sign conditions of Theorem 2.1, that the mask keeps the Hamiltonian and the loss decreasing at least as fast as the original system.

> [!notation]
> - $u_t$ — the negative update direction that the base optimizer proposes at step $t$.
> - $h_t$ — the alignment mask at step $t$: one in each coordinate where $u_t$ and $g_t$ agree in sign.
> - $\bar\eta$ — the learning rate after the rescaling by the alignment mask.
> - $\psi$ — the mask map of the source's Theorem 2.1, written `phi` there.
> - $e$ — the damping constant that Algorithm 2 of the source adds to the denominator of the C-AdamW update.

```quote
Cautious optimizers avoid this issue by adding a simple mask function based on the sign consistency of $\bm{u}_{t}$ and $\bm{g}_{t}$: [...] $\displaystyle\bm{w}_{t+1}\leftarrow\bm{w}_{t}-\epsilon_{t}\bm{u}_{t}\circ\phi(\bm{u}_{t}\circ\bm{g}_{t}),$ [...] so that the update is zeroed out for coordinates on which the sign of $\bm{u}_{t}$ and $\bm{g}_{t}$ are inconsistent. [...] $\displaystyle\alpha({\bm{x}})=\frac{\mathtt{dim}({\bm{v}}x)}{\mathtt{nnz}({\bm{v}}x>0)+\xi},$ [...] Here $\xi>0$ is a positive constant, which we set to $\xi=1$ by default.
```

## Remarks

- The source writes the parameters as `w`, the step size as `\epsilon_{t}`, the update as `u_t`, the mask as `\phi_{t}`, the rescaled step size as `\overline{\epsilon}_{t}`, the number of parameters as `d` and the number of kept coordinates as `\left\lVert\bm{\phi}_{t}\right\rVert_{0}`; this note translates them into the wiki's $\theta$, $\eta$, $u_t$, $h_t$, $\bar\eta$, $p$ and $\lVert h_t \rVert_0$.
- Algorithm 1 of the source is the whole modification: it multiplies the update by the mask and rescales the step, and it is applied inside the base optimizer, which keeps its own state. The rescaling in Algorithm 1 and in equation (1) agrees with the count above. Algorithm 2 (C-AdamW) applies the mask and the rescaling to its update and then adds weight decay with the rescaled step; Algorithm 3 (C-Lion) applies the mask and the rescaling to its update but adds weight decay with the original step size, written `\epsilon` in that algorithm.
- The source argues that a cautious optimizer does not get stuck at a non-stationary point of the loss even when the update is entirely masked, because the update direction keeps accumulating gradients (Section 1); in Algorithms 2 and 3 the mask acts on the update only, and the momentum and second-moment updates are unchanged by it.
- Theorem 2.3 of the source compares one cautious step with one base step from the same starting point, under a bound on the step size; Theorem 2.4 instead guarantees that one cautious step decreases the cautious optimizer's own loss at every step under a stronger mask condition; the source does not extend the one-step advantage to several steps, because after the first step the two optimizers explore different regions (Section 2.3).
