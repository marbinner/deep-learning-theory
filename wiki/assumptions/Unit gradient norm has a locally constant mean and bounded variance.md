---
type: assumption
summary: At each step the squared norm of the unit gradient has a conditional mean that stays constant over nearby steps, a bounded conditional variance, and a positive lower bound.
axis: trajectory
source: "[[wan2021spherical]]"
locator: "Theorem 1, assumptions 2 and 3"
review: draft
---

At step $t$ of [[Stochastic gradient descent (definition)|stochastic gradient descent]], let $g_t$ be the stochastic gradient of the loss of a layer whose output is unchanged when its weight vector $v_t$ is scaled by a positive constant, and let

$$\tilde g_t = \lVert v_t \rVert \, g_t$$

be the **unit gradient**: the gradient of the loss at the weight scaled to unit norm. There are constants $M > 0$, $V > 0$ and $c > 0$, with $c > 2\left[\frac{2\lambda\eta}{1 - 2\lambda\eta}\right]^2 M$, such that, conditioned on the current weight $v_t$,

$$\mathbb{E}\bigl[\lVert \tilde g_t \rVert^2 \mid v_t\bigr] = M, \qquad \mathbb{E}\bigl[(\lVert \tilde g_t \rVert^2 - M)^2 \mid v_t\bigr] \le V, \qquad \lVert \tilde g_t \rVert^2 > c .$$

```quote
Assume the loss function is $\mathcal{L}(\bm{X};\bm{w})$ with scale-invariant weight $\bm{w}$, denote $\bm{g}_{t}=\frac{\partial\mathcal{L}}{\partial\bm{w}}\big|_{\bm{X}_{t},\bm{w}_{t}}$, $\tilde{\bm{g}}_{t}=\bm{g}_{t}\cdot||\bm{w}_{t}||_{2}$. Considering the update rule of SGD with weight decay,

$$\bm{w}_{t+1}=\bm{w}_{t}-\eta\cdot(\bm{g}_{t}+\lambda\bm{w}_{t})$$

(16)

where $\lambda,\eta\in(0,1)$. If the following assumptions hold: 1) $\lambda\eta<<1$; 2) $\exists L,V,\in\mathbb{R}^{+}$, $\mathbb{E}[||\tilde{\bm{g}}_{t}||_{2}^{2}|\bm{w}_{t}]=L$, $\mathbb{E}[(||\tilde{\bm{g}}_{t}||_{2}^{2}-L)^{2}|\bm{w}_{t}]\leq V$; 3) $\exists l\in\mathbb{R}^{+}$, $||\tilde{\bm{g}}_{t}||_{2}^{2}>l$, $l>2[\frac{2\lambda\eta}{1-2\lambda\eta}]^{2}L$ [...]
```

> [!notation]
> - $v$ — the weight vector of one scale-invariant layer, in place of the whole parameter vector $\theta$.
> - $\tilde g_t$ — the unit gradient at step $t$: the gradient of the loss at the weight scaled to unit norm.
> - $M$ — the mean of the squared norm of the unit gradient, conditioned on the current weight.
> - $V$ — the bound on the conditional variance of the squared norm of the unit gradient.
> - $c$ — the lower bound on the squared norm of the unit gradient.

## Remarks

- The assumption is about a neighbourhood of steps, not about the whole run: the source says the expectation need only stay unchanged locally, and when it changes the weight norm follows it to a new equilibrium.
- The lower bound and the inequality on $c$ keep the squared unit gradient from falling far below its mean, which the proof uses to compare the decay with the growth from noise.
- The assumption bounds the squared norm of the unit gradient, not the squared norm of the gradient itself; dividing the squared norm of the unit gradient by the squared weight norm recovers the squared gradient norm.
- The source writes the weight vector as `w`; this note writes $v$.
