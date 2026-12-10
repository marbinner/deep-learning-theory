---
type: assumption
summary: For the source's one-hidden-layer linear network, the fixed gradient descent learning rate lies strictly between two over and four over the initial curvature, the range of the solvable model's catapult phase.
axis: regime
source: "[[lewkowycz2020large]]"
locator: "Sections 1.3 and 2.1"
review: draft
---

For the one-hidden-layer linear network of [[lewkowycz2020large]], the learning rate $\eta$ of [[Gradient descent (definition)|gradient descent]] is fixed at every step and the curvature at initialization, the top eigenvalue $\lambda_0$ of the [[Neural tangent kernel (definition)|neural tangent kernel]] of the model at its initial parameters, satisfy

$$\frac{2}{\lambda_0} < \eta < \frac{4}{\lambda_0}.$$

```quote
Two learning rates that will be important in the analysis are $\eta_{\rm crit}=2/\lambda_{0}$ and $\eta_{\rm max}=4/\lambda_{0}$. [...] The maximum learning rate is approximately given by $\eta_{\rm max}=c_{\mathrm{act.}}/\lambda_{0}$, where $c_{\mathrm{act.}}$ is an architecture-dependent constant. [...] For networks with ReLU non-linearity we find empirically that $c_{\mathrm{act.}}\approx 12$. For the theoretical model, we show that $c_{\mathrm{act.}}=4$.
```

## Remarks

- The source calls the two bounds `eta_crit` $= 2/\lambda_0$ and `eta_max` $= 4/\lambda_0$, and takes $\lambda$ to be the top eigenvalue of the kernel, which it writes as a local measure of the loss landscape curvature similar to the top eigenvalue of the Hessian. The source writes the initial curvature `λ_0` and the learning rate `η`.
- The source states this band for its one-hidden-layer linear model, where the architecture-dependent constant `c_act.` is $4$; the upper bound $4/\lambda_0$ is that model's maximum, not a proved bound for gradient descent in general. For the ReLU networks the source trains, it reports the maximum empirically at about $12/\lambda_0$ and conjectures that value; a condition for those experiments would name $12/\lambda_0$, which the source does not derive.
- This is the opposite of [[Sharpness below the stability threshold]], which bounds the step size by the sharpness during the run. Here the bound is by the curvature at initialization: in the catapult phase the curvature falls during training, so the product $\eta\lambda_t$ ends below $2$ although it starts above it.
- The source uses the condition only as the description of the middle of its three phases, the lazy phase being $\eta < 2/\lambda_0$ and the divergent phase $\eta > 4/\lambda_0$; nothing in the source states an implication between this condition and conditions on the step size of other papers.
