---
type: assumption
summary: Near the initial parameters, the training loss of a ReLU network is a twice continuously differentiable function of its path lifting, as when no training input sits at the kink of a unit.
axis: objective
source: "[[marcotte2026intrinsic]]"
locator: "Assumption 2.1 and Example 2.3"
uses: ["[[Intrinsic dynamic property]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

On an open set of parameters that contains the initialization, the training loss of a ReLU network is $\mathcal{L}(\theta) = \mathcal{G}(\psi(\theta))$, where $\psi$ is the path lifting of the network, a vector with one product of weights for each path through it, and $\mathcal{G}$ is twice continuously differentiable.

```quote
There is a function $f\in\mathcal{C}^{2}(\Omega,\mathbb{R})$ such that

$$\forall\theta\in\Omega,\quad\ell(\theta)=f(\phi(\theta)).$$ (2) [...] a “local” $f$ valid in a neighborhood of $\theta$. A similar factorization is possible for deeper ReLU networks
```

## Remarks

- For a two-layer network the condition holds near every parameter vector at which no training input gives a hidden unit the activation input zero, if the loss is twice continuously differentiable in the prediction. Which units are active on which training input is then fixed nearby, and the output is linear in the path lifting (Example 2.3 of the source).
- The function $\mathcal{G}$ changes when a unit switches on or off for a training input.
- A penalty on the weights is not a function of the path lifting and is excluded.
