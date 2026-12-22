---
type: assumption
summary: "The derivative of the activation is bounded, and its value at a standard Gaussian input is as likely to be a number as its opposite."
axis: architecture
review: draft
---

The activation $\varphi$ is Lipschitz. For $g\sim\mathcal{N}(0,1)$ the random variables $\varphi'(g)$ and $-\varphi'(g)$ have the same law, and they are not always zero.

> [!notation]
> - $g$ — a standard Gaussian variable.
> - $h$ — the input of the activation.
> - $t_0$ — the median of $\lvert g\rvert$, about 0.674.

## Remarks

- **What it allows.** Every even Lipschitz activation, such as $\lvert h\rvert$ or $\cos h$, whose derivative is odd. Also odd activations whose derivative is balanced, such as the integral of the sign of $\lvert h\rvert-t_0$.
- **What it excludes.** Monotone activations such as ReLU and tanh. The mean of $\varphi'(g)$ is the first Hermite coefficient of $\varphi$, and here it is zero.
- **What it buys.** The gradients of two neurons with orthogonal weights are uncorrelated, although both neurons see the same input and the same label. So neurons that are trained on one stream of examples stay almost orthogonal, and they search almost independently.
