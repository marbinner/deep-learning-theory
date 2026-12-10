---
type: result
summary: With a continuous data-fidelity term and a penalty on the parameter cost, the parameter-space and function-space problems have equal infima, and minimizers transfer.
rigor: proved
kind: theorem
provenance: published
source: "[[ongie2026representation]]"
locator: "Theorem 3.19"
assumes: ["[[Continuous data fidelity with a penalty on the parameter cost]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
quantity: "[[Representation cost (definition)]]"
review: draft
---

Let the training objective be a [[Continuous data fidelity with a penalty on the parameter cost|continuous data-fidelity term plus a penalty on the parameter cost]], with penalty strength $\lambda>0$, and let the [[Representation cost (definition)|representation cost]] be the one induced by the same model and the same parameter cost. Then the infimum of the objective over the parameters equals the infimum over the functions of the data-fidelity term plus the same multiple of the representation cost, and the minimizers transfer: a parameter vector that minimizes the objective computes a function that minimizes the function-space objective; and if a function minimizes the function-space objective, is represented by the model, and a parameter vector computes it at a cost equal to its representation cost, then that parameter vector minimizes the objective.

```quote
Suppose that $\AOp:\mathcal{B}\to\mathbb{R}^{M}$ is $w^{*}$-continuous, that $G:\mathbb{R}^{M}\to\mathbb{R}$ is continuous, and that $\lambda>0$. Then

$$\inf_{\theta\in\Theta}G(\AOp f_{\theta})+\lambda C(\theta)=\inf_{f\in\mathcal{F}_{\Theta}}G(\AOp f)+\lambda R_{\Theta}(f)=\inf_{f\in\mathcal{F}}G(\AOp f)+\lambda R(f).$$

(3.66)

Consequently, the minimizer transfer statements in Lemma 3.18 apply.
```

## Proof

In the source, Theorem 3.19. The first equality is the definition of the parametric representation cost: the infimum over the parameters of the objective is the infimum over the functions that the model represents, with the parameter cost replaced by its smallest value. The second equality holds because the data-fidelity term is continuous, so the function-space objective is the lower semicontinuous regularization of the objective over the represented functions, and that regularization preserves the infimum. The transfer statements are then Lemma 3.18 of the source, applied to the common value.

## Remarks

- The source states the theorem in an ambient dual Banach space, with a weak* topology and a linear observation operator, of which the map to the values of the function at the training inputs is the example for data fitting; the statement above is the same statement in words, with that observation operator read as the values of the function on the sample.
- The theorem is about infima and minimizers, not about an algorithm: it says nothing about which minimizer a training run reaches.
- For the two-layer ReLU architecture with the squared weight norm, the function-space penalty is the closed form of [[The representation cost of a univariate two-layer ReLU network is the maximum of the variation and the end-slope sum]], and the transfer of minimizers is the content of [[Weight decay on a two-layer ReLU network is a penalty on the representation cost]].
- The source also treats data-fidelity terms that are not continuous, such as equality constraints, under stronger structural conditions on the cost (Theorem 3.21); the condition above does not cover those.