---
type: result
summary: On a river valley loss landscape, stochastic gradient descent at a constant small rate has an expected loss above the river loss by a hill term that grows linearly in the learning rate.
rigor: proved
kind: theorem
provenance: published
source: "[[wen2024river]]"
locator: "Theorem 3.4"
about: ["[[Choosing when to anneal]]"]
assumes: ["[[The loss is a river valley landscape]]"]
independent-of: [data, target, architecture, initialization, regime]
quantity: ["[[Suboptimality of an iterate]]"]
models: []
architectures: []
review: draft
---

On a loss that is a [[The loss is a river valley landscape|river valley landscape]] with a straight river, under the regularity assumptions of the source (Assumptions 3 and 4, which bound the nuclear norm of the Hessian and the third-order gradient), for [[Stochastic gradient descent (definition)|SGD]] at a constant rate $\eta$ small enough (depending on the regularity constants), with the gradient noise of the source's Equation 4 — Gaussian, with covariance $\sigma^2$ times the orthogonal projection away from the river direction, so it is zero along the river — for every step $k$ in the stable range there is a time near $\eta k$ at which the expected loss of the iterate minus the loss along the reference flow on the river equals

$$(p-1)\,\eta\,\sigma^2/2 + \varepsilon_L ,$$

the hill term $(p-1)\,\eta\,\sigma^2/2$ growing linearly in the rate, with an error $\varepsilon_L$ small relative to $(p-1)\,\eta\,\sigma^2$. The source writes `d` for the number of parameters, so there are `d-1` hill directions orthogonal to the river; this note writes that count $p$, the wiki's symbol for the number of trainable parameters; $\sigma$ is the scale of that Gaussian noise in the hill directions; and $\gamma$ is the eigengap curvature across the hills.

```quote
Suppose a loss $L$ is a river valley (Definition 3.1) and satisfies Assumptions 3 and 4. [...] the SGD iterates (defined in Equation 4) with $\eta_{k}=\eta$ satisfies that for any integer $k\in[1/{\eta\gamma},T_{\mathrm{max}}/\eta]$, there exists a $\tilde{t}\in[(1-\epsilon_{t})\eta k,(1+\epsilon_{t})\eta k]$ satisfying that, [...] However, the stochasticity introduces an additional hill component $(d-1)\eta\sigma^{2}/2$ to the expected loss at the iterate. The hill component increases linearly with the learning rate.
```

> [!notation]
> - $\gamma$ — the curvature of the loss across the hillsides: the eigengap constant of the source's Assumption 2.3.
> - $T_{\max}$ — the horizon of the analysis, in continuous time.
> - $\varepsilon$ — the small errors of the approximation: $\varepsilon_t$ the relative time-alignment error and $\varepsilon_L$ the error of the loss approximation, both small relative to the hill term. The source writes them `epsilon`.
> - $\tau$, $\rho$, $C$, $\kappa'$, $M$ — the regularity constants of Assumptions 3 and 4: the bound on the nuclear norm of the Hessian, the cubic-error constant, the logarithmic constant, the bound on the change of the Hessian, and the loss bound off the river.

## Proof

The source proves it in Section A.6: the iterates track the reference flow constrained to the river, and the noise injected orthogonally to the river keeps them oscillating at height of order $\eta$, which contributes the hill term $(p-1)\eta\sigma^2/2$ to the expected loss.

## Remarks

- The result is conditional on the loss being a river valley landscape (Definition 3.1 of the source) with a straight river; the source states that the theorem considers only the case where the river direction is a constant vector, and conjectures an extension, verified on a toy loss.
- The theorem is about [[Stochastic gradient descent (definition)|SGD]] with the gradient noise of the source's Equation 4: Gaussian, of covariance $\sigma^2$ times the projection onto the mountain directions, and so with no component along the river. It is a statement about that noise model, not about arbitrary gradient noise; the language-model runs of the source use [[Adam]] and [[AdamW]].
- It quantifies the cost of the sustained high learning rate that [[Choosing when to anneal]] asks about: at a constant rate the extra loss is linear in the rate and does not go away, which is why the schedule must decay at the end.
- It is a theory result for SGD on a river valley loss, with no named model system or architecture; the source's experiments are on language models trained with Adam.