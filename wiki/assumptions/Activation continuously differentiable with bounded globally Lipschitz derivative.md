---
type: assumption
summary: The activation is continuously differentiable and its derivative is bounded and globally Lipschitz.
axis: architecture
source: "[[young2026onestep]]"
locator: "Assumption 4, item (G)"
review: draft
---

The activation $\varphi$ is continuously differentiable, and its derivative $\varphi'$ is bounded and globally Lipschitz: there is a constant such that $\lvert \varphi'(z) - \varphi'(z') \rvert$ is at most that constant times $\lvert z - z' \rvert$ for all real $z$ and $z'$, and $\lvert \varphi' \rvert$ is bounded by a fixed number.

```quote
(G) $\sigma$ is continuously differentiable, and $\sigma^{\prime}$ is bounded and globally Lipschitz.
```

> [!notation]
> - $z, z'$ — real arguments of the activation.

## Remarks

- The source writes the activation as `σ` and its derivative as `σ'`; this wiki writes $\varphi$ and $\varphi'$.
- This is item (G) of [[young2026onestep]]'s Assumption 4, the gradient regularity condition. It controls the regularity of the gradient of the network; the source notes that item (G) alone implies its item (F), the uniform boundedness of the Hermite coefficients, whenever the initial preactivation variances are bounded away from zero.
- The condition does not require the activation itself to be bounded: the source's examples include sigmoid, $\tanh$ and softplus, and its Proposition 8 uses $\sigma(t) = 0.1 t + \cos t - \mathrm{e}^{-1/2}$, which is unbounded. It is therefore weaker than a [[Bounded Lipschitz activation]] condition on the activation, and distinct from a [[Bounded derivative of the activation]] condition, which bounds the derivative but does not ask for continuous differentiability or a Lipschitz derivative.