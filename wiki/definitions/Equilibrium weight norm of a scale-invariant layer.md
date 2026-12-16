---
type: definition
kind: quantity
summary: The weight norm at which a scale-invariant layer settles under stochastic gradient descent with weight decay, when the shrink from the decay balances the growth from gradient noise.
source: "[[wan2021spherical]]"
locator: "Theorem 1"
review: draft
---

The **equilibrium weight norm** of a scale-invariant layer is the norm $v_{\mathrm{eq}}$ to which the layer's weight norm tends under stochastic gradient descent with weight decay, when the shrink caused by the decay balances the growth caused by gradient noise. For a layer whose squared unit gradient has conditional mean $M$, as in [[Unit gradient norm has a locally constant mean and bounded variance]], it is

$$v_{\mathrm{eq}} = \left(\frac{M\eta}{2\lambda}\right)^{1/4},$$

with $\eta$ the learning rate and $\lambda$ the strength of the weight decay.

```quote
Assume the loss function is $\mathcal{L}(\bm{X};\bm{w})$ with scale-invariant weight $\bm{w}$, denote $\bm{g}_{t}=\frac{\partial\mathcal{L}}{\partial\bm{w}}\big|_{\bm{X}_{t},\bm{w}_{t}}$, $\tilde{\bm{g}}_{t}=\bm{g}_{t}\cdot||\bm{w}_{t}||_{2}$. Considering the update rule of SGD with weight decay,

$$\bm{w}_{t+1}=\bm{w}_{t}-\eta\cdot(\bm{g}_{t}+\lambda\bm{w}_{t})$$

(16)

where $\lambda,\eta\in(0,1)$. If the following assumptions hold: 1) $\lambda\eta<<1$; 2) $\exists L,V,\in\mathbb{R}^{+}$, $\mathbb{E}[||\tilde{\bm{g}}_{t}||_{2}^{2}|\bm{w}_{t}]=L$, $\mathbb{E}[(||\tilde{\bm{g}}_{t}||_{2}^{2}-L)^{2}|\bm{w}_{t}]\leq V$; 3) $\exists l\in\mathbb{R}^{+}$, $||\tilde{\bm{g}}_{t}||_{2}^{2}>l$, $l>2[\frac{2\lambda\eta}{1-2\lambda\eta}]^{2}L$. Then $\exists B>0$, $w^{*}=\sqrt[4]{L\eta/(2\lambda)}$, we have

$$\mathbb{E}[||\bm{w}_{T}||_{2}^{2}-(w^{*})^{2}]^{2}\leq(1-4\lambda\eta)^{T}B+\frac{V\eta^{2}}{l}.$$
```

> [!notation]
> - $v_{\mathrm{eq}}$ — the equilibrium weight norm of a scale-invariant layer.
> - $M$ — the mean of the squared norm of the unit gradient, conditioned on the current weight.

## Remarks

- The source writes the equilibrium weight norm as `w^*` and the weight vector as `w`; this note writes $v_{\mathrm{eq}}$ and $v$, and the source's $w^{*2}$ is $v_{\mathrm{eq}}^2$.
- The square of the equilibrium norm is the fixed point of the expected squared norm: it grows with the noise level $M$ and the learning rate $\eta$ and falls with the decay strength $\lambda$.
- [[vanlaarhoven2017l2]] derives the same fourth-root dependence of the norm on $\eta$ and $\lambda$ from a Gaussian model of the stochastic gradients and calls the result an approximation, while [[wan2021spherical]] states it as the limit of a theorem under the assumption on the unit gradient.
