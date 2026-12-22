---
type: assumption
summary: The output of one unit is a bounded, continuously differentiable function of its parameters and of the input, with a bounded gradient, and the gradient in the parameters is Lipschitz in both.
axis: architecture
source: "[[guillin2026uniform]]"
locator: "Section 2.1, Assumptions (A1) and (A3)"
models: ["[[Two-layer network]]"]
review: draft
---

A [[Two-layer network (definition)|two-layer network]] averages the outputs $\upsilon(x;\theta_j)$ of its units, where $\theta_j\in\mathbb{R}^D$ holds all the parameters of unit $j$. The unit $\upsilon$ is continuously differentiable in $(\theta,x)$, and for all parameters and inputs

$$|\upsilon(x;\theta)|\leq M_\upsilon,\qquad \lVert\nabla_{(\theta,x)}\upsilon(x;\theta)\rVert\leq G_\upsilon .$$

The gradient $\nabla_\theta\upsilon$ is Lipschitz in the input with constant $\Lambda_{\mathrm{in}}$ and in the parameters with constant $\Lambda_{\mathrm{par}}$.

> [!notation]
> - $D$ — the dimension of the parameter of one neuron.
> - $\upsilon(x;\theta)$ — the output of one neuron with parameters $\theta$ on input $x$.
> - $M_\upsilon$ — the bound on the output of a unit.
> - $G_\upsilon$ — the bound on the gradient of the output of a unit in its parameters and in the input.
> - $\Lambda_{\mathrm{in}}$ — the Lipschitz constant of $\nabla_\theta\upsilon$ in the input.
> - $\Lambda_{\mathrm{par}}$ — the Lipschitz constant of $\nabla_\theta\upsilon$ in the parameters of the unit.

```quote
The activation function $\sigma_{*}\in\mathcal{C}^{1}(\mathbb{R}^{D}\times\mathbb{R}^{d})$; moreover, $\sigma_{*}$ is uniformly bounded with bounded mixed gradient, namely
```

## Remarks

- The source writes the unit as `σ_*`, its bound as `B`, the bound on the gradient as `M` and the two Lipschitz constants as `L_x` and `L_θ`.
- The source says that the condition excludes activations that are not smooth or not bounded, such as the ReLU (Section 2.1). Its Section 4 extends the results to units that grow at most linearly in the parameters, if the data and the initial neurons are bounded and the ridge penalty is strong enough to keep the neurons in a fixed ball. The ReLU stays excluded there, because it is not smooth.
- Both versions ask for a gradient that is bounded over all parameters. Read literally, this leaves out common units. The gradient of $\varphi(w^\top x+b)$ in $x$ is $\varphi'(w^\top x+b)\,w$, which has no bound over all $w$ and $b$, and with a trained output weight $a$ the gradient in $w$ has no bound over all $a$ either. This is the wiki's reading, and the source does not discuss it.
- [[Bounded smooth feature map]] is close to this condition. It asks that the unit be smooth in the parameters uniformly in the input, and says nothing about its dependence on the input.
