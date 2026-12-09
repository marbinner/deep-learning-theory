---
type: definition
kind: quantity
summary: A function of the parameters whose value does not change along the trajectory of gradient flow of a loss.
source: "[[zhao2023symmetries]]"
locator: "Section 5"
uses: ["[[Gradient flow (definition)]]", "[[Rescaling symmetry]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let $\theta_t$ follow the [[gradient flow (definition)|gradient flow]] of a loss $\mathcal{L}$ from an initialization $\theta_0$. A **conserved quantity** of that flow is a function $Q$ of the parameters with

$$\frac{\mathrm{d}}{\mathrm{d}t} Q(\theta_t) = 0 \qquad \text{for every } t \ge 0 ,$$

so that $Q$ takes the same value at every two times along the trajectory.

```quote
A conserved quantity of GF is a function $Q$ [...] such that the value of $Q$ at any two time points [...] along a GF trajectory is the same
```

> [!notation]
> - $Q$ — a conserved quantity: a function of the parameters that gradient flow leaves constant.

## Remarks

- The source derives one conserved quantity from each element of the Lie algebra of a [[rescaling symmetry]] of the loss, its Proposition 5.1; the layer imbalance of a [[deep linear network (definition)|deep linear network]], $\lVert W^{(l+1)} \rVert^2 - \lVert W^{(l)} \rVert^2$ for successive layers, is the example it cites from earlier work.
- A conserved quantity is exact for gradient flow. Under [[Gradient descent (definition)|gradient descent]] with a finite learning rate it drifts; the source bounds the drift by the square of the learning rate in the two-layer linear case and reports that the drift is small in its experiments.
- Any function of a conserved quantity is a conserved quantity, so the conserved quantities of a symmetry form a family, and the values that common initializations give them decide which part of the flat minima of the symmetry gradient flow explores.