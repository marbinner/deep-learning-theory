---
type: assumption
summary: "The network has one hidden layer without biases, all its output weights are fixed at one over the square root of the width, and its activation is any function with a Hermite expansion."
axis: architecture
source: "[[zhou2026mesoscopic]]"
locator: "Section II.1, Eqs. (2) and (4)"
models: ["[[Two-layer network]]", "[[Committee machine]]"]
review: draft
---

The network is

$$f(x; W) = \frac{1}{\sqrt{m}} \sum_{j=1}^m \varphi\!\left(\frac{\langle w_j, x \rangle}{\sqrt{d}}\right).$$

Only the first-layer weights $w_1, \dots, w_m$ are trained, and there are no biases. The activation $\varphi$ is any function with an expansion in Hermite polynomials. Its coefficients are $\mu_k = \mathbb{E}\, \varphi(z)\, \mathrm{He}_k(z)$ for a standard normal $z$.

```quote
The student network possesses the same architecture and produces the prediction $\displaystyle y_{t}\coloneq y({\mathbf{x}}_{t})\coloneq\frac{\mathbf{1}^{\intercal}}{\sqrt{k}}\sigma\Big(\frac{{\mathbf{W}}{\mathbf{x}}_{t}}{\sqrt{d}}\Big).$ (2) [...] Networks with fixed second-layer weights, also called committee machines, are a standard model of neural networks
```

> [!notation]
> - $\mathrm{He}_k$ — the Hermite polynomial of degree $k$ with leading coefficient one.
> - $\mu_k$ — the Hermite coefficient of degree $k$ of the activation.
> - $z$ — a standard normal variable.

## Remarks

- The source leaves trained output weights and deeper networks to later work (Section II.1).
