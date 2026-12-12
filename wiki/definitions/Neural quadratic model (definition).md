---
type: definition
kind: object
aliases: [Neural quadratic model, NQM]
summary: The second-order Taylor expansion of a network's output around its initialization, the model on which the catapult phase is proved for a shallow ReLU network.
axis: architecture
source: "[[zhu2024quadratic]]"
locator: "Section 1, Eq. (2)"
review: draft
---

A **neural quadratic model** is the second-order Taylor expansion of a network's output $f(x; \theta)$ around its initialization $\theta_0$:

$$f_{\mathrm{quad}}(\theta) = f(x; \theta_0) + (\theta-\theta_0)^\top \nabla_\theta f(x; \theta_0) + \frac{1}{2}(\theta-\theta_0)^\top \mathrm{H}_f(\theta_0)(\theta-\theta_0),$$

with $\nabla_\theta f(x; \theta_0)$ the gradient of the output with respect to the parameters at initialization and $\mathrm{H}_f(\theta_0)$ its Hessian there. For a two-layer fully connected ReLU network of width $m$ on an input $x \in \mathbb{R}^{d}$, the network is

$$f(x; \theta)=\frac{1}{\sqrt{m}}\sum_{j=1}^{m}a_j\,\varphi\!\left(\frac{1}{\sqrt{d}}\,w_j^\top x\right),$$

with first-layer weights $w_j \in \mathbb{R}^{d}$, second-layer weights $a_j \in \mathbb{R}$ and the ReLU activation $\varphi$, and its expansion $f_{\mathrm{quad}}$ has the closed form

$$f_{\mathrm{quad}}(x;\theta) = f(x;\theta_0) + \frac{1}{\sqrt{md}}\sum_{j=1}^{m} a_{0,j}(w_j-w_{0,j})^\top x\,\mathbf{1}\{w_{0,j}^\top x \ge 0\} + \frac{1}{\sqrt{md}}\sum_{j=1}^{m}(a_j-a_{0,j})\,\varphi(w_{0,j}^\top x) + \frac{1}{\sqrt{md}}\sum_{j=1}^{m}(a_j-a_{0,j})(w_j-w_{0,j})^\top x\,\mathbf{1}\{w_{0,j}^\top x \ge 0\},$$

where the subscript $0$ marks the value at initialization, and the initialization is $w_{0,j} \sim \mathcal{N}(0, I_d)$ and $a_{0,j} \in \operatorname{Unif}\{-1, 1\}$ independently.

> [!notation]
> - $a_j$ — the second-layer weight of unit $j$ of the two-layer network; $a_{0,j}$ its value at initialization.
> - $\mathrm{H}_f(\theta_0)$ — the Hessian of the network's output with respect to the parameters at initialization; the wiki writes it $\mathrm{H}_f$ because $H$ alone is reserved for the Hessian of the training objective.

```quote
We define Neural Quadratic Model (NQM) by the second order Taylor series expansion of $f({\mathbf{w}};{\boldsymbol{x}})$ around the point ${\mathbf{w}}_{0}$: [...] Here in the notation we suppress the dependence on the input data ${\boldsymbol{x}}$, and $H_{f}({\mathbf{w}}_{0})$ is the Hessian of $f$ with respect to ${\mathbf{w}}$ evaluated at ${\mathbf{w}}_{0}$. Note that $f_{{\mathrm{quad}}}({\mathbf{w}})=f_{{{\mathrm{lin}}}}({\mathbf{w}})+\frac{1}{2}({\mathbf{w}}-{\mathbf{w}}_{0})^{T}H_{f}({\mathbf{w}}_{0})({\mathbf{w}}-{\mathbf{w}}_{0})$.
```

## Remarks

- The model is the next rung above the [[Neural tangent kernel (definition)|linearized network]] in the ladder of expansions: the linear model keeps the first-order term, the neural quadratic model adds the second-order term, and the loss of a squared-loss-trained neural quadratic model is quartic in the parameters, so its Hessian moves during training. This is what lets the model show the [[Catapult mechanism|catapult]] that the linear model cannot.
- The source writes the network with `u` the first-layer weights, `v` the second-layer weights and `σ` the ReLU activation, the output being the width-normalised sum over units of `v_i σ(u_i^T x / √d)`; this note translates those into the wiki's $w_j$, $a_j$ and $\varphi$, and writes the source's expansion (its `g`) as $f_{\mathrm{quad}}$.
- The source notes that neural quadratic models sit inside a more general class of quadratic models, and that the two-layer linear network of [[lewkowycz2020large]] is the special case with the linear feature term zero (Section 1, Eq. (3) and Appendix M).
- The deviation from the linear approximation inside a fixed ball around initialization is $\tilde{O}(1/\sqrt{m})$ in width, so the neural quadratic model transitions to linearity continuously; what is discontinuous is the dynamics, whose domain of catapult convergence can be independent of the width (Section 1, "Discontinuity in dynamics transition").