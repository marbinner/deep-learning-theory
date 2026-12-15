---
type: definition
kind: procedure
summary: One-pass spherical SGD that takes two gradient steps on each fresh example, the first at the current weights and the second at a linearly perturbed copy.
axis: algorithm
source: "[[arnaboldi2024repetita]]"
locator: "Algorithm 1 and Assumption 3"
review: draft
---

At step $t$, draw a fresh example $(x_t, y_t)$ from the data distribution and set the intermediate iterate

$$\tilde w_t = w_t - \rho\,\nabla_w \ell\bigl(f(x_t; w_t, a_0), y_t\bigr),$$

using the same example. Then take one projected gradient step on the sphere,

$$w_{t+1} = \frac{w_t - \gamma\,\nabla^{\bot}_w \ell\bigl(f(x_t; \tilde w_t, a_0), y_t\bigr)}{\bigl\lVert w_t - \gamma\,\nabla^{\bot}_w \ell\bigl(f(x_t; \tilde w_t, a_0), y_t\bigr)\bigr\rVert},$$

where $\nabla^{\bot}_w$ is the spherical gradient, $\gamma$ is the learning rate and $\rho$ is the inner step size. The second-layer weights $a_0$ are held fixed. This is the source's single-sample version of Algorithm 1, with the two gradient evaluations at step $t$ using the same example.

```quote
For each algorithmic step, we update the hidden layer neurons $W=\{\mathbf{w}_{j}\}_{j\in[p]}$ with the program $\mathcal{A}\mathrel{\mathop{\mathchar 58\relax}}(\mathbf{w}_{j,t},\gamma,\rho,n_{b})\in\mathbb{R}^{d+3}\to\mathbf{w}_{t+1,j}\in\mathbb{R}^{d}$.

#### Algorithm 1 (Optimizer Main Step) .

$\displaystyle\mathbf{w}_{t+1,j}$
$\displaystyle=\mathcal{A}(\mathbf{w}_{t},\gamma,\rho,n_{b})=\mathbf{w}_{t,j}-\frac{\gamma}{n_{b}}\sum_{\nu\in[n_{b}]}\nabla_{\mathbf{w}_{t,j}}\mathcal{L}\left(f(\mathbf{z}^{\nu};\tilde{W}_{t}(\rho),\mathbf{a}_{0}),y^{\nu}\right)$

(5)

$\displaystyle\tilde{\mathbf{w}}_{t,j}(\rho)$
$\displaystyle=\mathbf{w}_{t,j}-\rho\nabla_{\mathbf{w}_{t,j}}\mathcal{L}\left(f(\mathbf{z}^{\nu};W_{t},\mathbf{a}_{0}),y^{\nu}\right)$

[...]

Algorithm 1 is run with single-sample steps ($n_{b}=1$), and uses the correlation loss

$$\mathcal{L}(y,\hat{y})=1-y\hat{y}.$$

We also consider a spherical version of Alg. 1, with

$$\mathbf{w}_{t+1}=\frac{\mathbf{w}_{t}-\gamma\nabla^{\bot}_{\mathbf{w}}\mathcal{L}\left(f(\mathbf{z}^{\nu};\tilde{\mathbf{w}}_{t}(\rho),a_{0}),y^{\nu}\right)}{\mathinner{\!\left\lVert\mathbf{w}_{t}-\gamma\nabla^{\bot}_{\mathbf{w}}\mathcal{L}\left(f(\mathbf{z}^{\nu};\tilde{\mathbf{w}}_{t}(\rho),a_{0}),y^{\nu}\right)\right\rVert}}$$

(12)

where $\nabla^{\bot}f=\nabla f-\langle\nabla f,\mathbf{w}\rangle\mathbf{w}$ is the spherical gradient.
```

> [!notation]
> - $\tilde w_t$ — the intermediate vector obtained from $w_t$ by one inner gradient step on the current example.
> - $\rho$ — the inner step size of the intermediate step.
> - $\gamma$ — the outer learning rate of the spherical update.
> - $a_0$ — the fixed second-layer weights.

## Remarks

- The source writes the hidden-layer vector as `\mathbf{w}_t`, its inner step size as `\rho`, its outer step size as `\gamma`, the example as `(\mathbf{z}^\nu,y^\nu)`, and the fixed output layer as `\mathbf{a}_0`; this note uses the wiki's $x_t,y_t,w_t$ and keeps $\rho,\gamma$ with the meanings declared above.
- The source calls the update an extra-gradient or lookahead-style step. After the intermediate point it evaluates the gradient of the loss on the same example, not on a fresh one. Thus each example is seen twice in two consecutive gradient evaluations.
- For a multi-index target the source chooses one independent inner step size per neuron; that choice is part of the theorem that cites this procedure, not of the single-neuron update above.
