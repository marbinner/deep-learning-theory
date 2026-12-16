---
type: result
summary: For a scale-invariant weight trained by stochastic gradient descent with weight decay, the squared weight norm converges in mean square to its equilibrium value.
rigor: proved
kind: theorem
provenance: published
source: "[[wan2021spherical]]"
locator: "Theorem 1"
assumes: ["[[Output invariant to a scaling of the weights]]", "[[Stochastic gradient descent (definition)]]", "[[Weight decay (definition)]]", "[[Unit gradient norm has a locally constant mean and bounded variance]]"]
independent-of: [data, target, initialization, objective, regime]
quantity: ["[[Equilibrium weight norm of a scale-invariant layer]]"]
review: draft
---

Let the network satisfy [[Output invariant to a scaling of the weights]] and be trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Weight decay (definition)|weight decay]] of strength $\lambda$ and learning rate $\eta$, where $0 < \eta, \lambda < 1$ and $\lambda\eta \ll 1$. Let $v_t$ be the weight vector of one scale-invariant layer at step $t$, $g_t$ its stochastic gradient of the loss, and $\tilde g_t = \lVert v_t \rVert g_t$ its unit gradient, under [[Unit gradient norm has a locally constant mean and bounded variance]]. Let $V$ be the variance bound and $c$ the lower bound of that assumption, and let $v_{\mathrm{eq}}$ be the [[Equilibrium weight norm of a scale-invariant layer|equilibrium weight norm]]. Then there is a constant $C > 0$ such that for every step $t$,

$$\mathbb{E}\left[\left(\lVert v_t \rVert^2 - v_{\mathrm{eq}}^2\right)^2\right] \le (1 - 4\lambda\eta)^t C + \frac{V\eta^2}{c}.$$

The [[Effective learning rate of a scale-invariant layer|effective learning rate]] is $\eta/\lVert v_t \rVert^2$, so the theorem describes the norm that sets it once the decay and the gradient noise balance; the bound does not say that the loss has decreased, because the assumptions concern the norm of the unit gradient and not its direction.

```quote
Assume the loss function is $\mathcal{L}(\bm{X};\bm{w})$ with scale-invariant weight $\bm{w}$, denote $\bm{g}_{t}=\frac{\partial\mathcal{L}}{\partial\bm{w}}\big|_{\bm{X}_{t},\bm{w}_{t}}$, $\tilde{\bm{g}}_{t}=\bm{g}_{t}\cdot||\bm{w}_{t}||_{2}$. Considering the update rule of SGD with weight decay,

$$\bm{w}_{t+1}=\bm{w}_{t}-\eta\cdot(\bm{g}_{t}+\lambda\bm{w}_{t})$$

(16)

where $\lambda,\eta\in(0,1)$. If the following assumptions hold: 1) $\lambda\eta<<1$; 2) $\exists L,V,\in\mathbb{R}^{+}$, $\mathbb{E}[||\tilde{\bm{g}}_{t}||_{2}^{2}|\bm{w}_{t}]=L$, $\mathbb{E}[(||\tilde{\bm{g}}_{t}||_{2}^{2}-L)^{2}|\bm{w}_{t}]\leq V$; 3) $\exists l\in\mathbb{R}^{+}$, $||\tilde{\bm{g}}_{t}||_{2}^{2}>l$, $l>2[\frac{2\lambda\eta}{1-2\lambda\eta}]^{2}L$. Then $\exists B>0$, $w^{*}=\sqrt[4]{L\eta/(2\lambda)}$, we have

$$\mathbb{E}[||\bm{w}_{T}||_{2}^{2}-(w^{*})^{2}]^{2}\leq(1-4\lambda\eta)^{T}B+\frac{V\eta^{2}}{l}.$$
```

> [!notation]
> - $C$ — a positive constant that depends on the initial weight norm and on the learning rate, the decay strength and the constants of the unit gradient assumption.

## Proof

In [[wan2021spherical]], Appendix A.2, Theorem 1: because the gradient is perpendicular to the weight, the squared norm satisfies Eq. (33), which after omitting terms of order $(\lambda\eta)^2$ is the recurrence

$$\lVert v_{t+1}\rVert^2 = (1 - 2\lambda\eta)\lVert v_t\rVert^2 + \frac{\lVert \tilde g_t \rVert^2 \eta^2}{\lVert v_t \rVert^2}.$$

The lower bound on the squared unit gradient norm keeps the squared weight norm away from zero after finitely many steps; expanding the conditional expectation of the squared deviation from the equilibrium squared norm (the source writes the squared weight norm as `x_t` and the equilibrium squared weight norm as `x^* = sqrt(L eta/(2 lambda))`, which is $v_{\mathrm{eq}}^2$) and applying the variance bound gives the geometric factor $1 - 4\lambda\eta$ and the residual term $V\eta^2/c$.

## Remarks

- The source writes the weight vector as `w`, the squared weight norm as `x_t`, the equilibrium squared norm as `x^*`, and the number of steps as `T`; this note writes $v_t$, $\lVert v_t\rVert^2$, $v_{\mathrm{eq}}^2$ and $t$.
- The theorem assumes only that the squared unit gradient has a locally constant conditional mean, a bounded variance and a lower bound, not that the optimization has converged; the source says this is why the equilibrium can be reached long before convergence.
- The source also states an analogous theorem for stochastic gradient descent with momentum as its Theorem 2; that statement is not repeated here.
