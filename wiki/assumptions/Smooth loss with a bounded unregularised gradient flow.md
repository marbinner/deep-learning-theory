---
type: assumption
summary: The loss is smooth and tame, and the gradient flow without weight decay stays bounded and so converges to a stationary point.
axis: [objective, trajectory]
source: "[[boursier2025theoretical]]"
locator: "Assumption 1"
about: ["[[Grokking]]"]
review: draft
---

Let $\mathcal{L} : \mathbb{R}^p \to \mathbb{R}_{\ge 0}$ be a loss and let $\theta^{\mathrm{GF}}$ be the solution of the unregularised gradient flow from $\theta_0$, with $\dot{\theta}^{\mathrm{GF}} = -\nabla_\theta \mathcal{L}(\theta^{\mathrm{GF}})$ and $\theta^{\mathrm{GF}}(0) = \theta_0$. The loss is three times continuously differentiable, its third derivative is locally Lipschitz, it is definable in an o-minimal structure, and $\theta^{\mathrm{GF}}(t)$ is bounded over $t \ge 0$.

```quote
The function $F$ is $\mathcal{C}^{3}$ on $\mathbb{R}^{d}$, its third derivative is locally Lipschitz and $F$ is definable in an o-minimal structure. Moreover, the solution $w^{\mathrm{GF}}$ to the gradient flow ODE (2) is bounded.
```

## Remarks

The regularity conditions make the gradient flow exist and be unique for all times. Definability makes a bounded trajectory converge to a limit point, which is then a stationary point of the loss. The boundedness excludes settings in which the unregularised iterates diverge, such as classification with a separable training set, which the source says lies outside its framework.
