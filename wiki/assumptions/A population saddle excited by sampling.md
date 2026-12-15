---
type: assumption
summary: "The initial point is stationary in the population, and a single example can push it along a direction of most negative curvature."
axis: [initialization, objective]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]","[[Saddle-to-saddle dynamics]]"]
review: draft
---

Fix an initial parameter vector $\theta_0$ at a [[Strict saddle|strict saddle]] of the [[Population risk|population risk]] $R$ as a function of the parameters. Write

$$J=\nabla^2 R(\theta_0),\qquad \kappa=-\lambda_{\min}(J)>0.$$

Let $P$ project orthogonally onto the whole eigenspace of $J$ with eigenvalue $-\kappa$. With $\hat h=-\nabla\hat R(\theta_0)$ for the sample average loss, require

$$\mathbb E\lVert P\hat h\rVert^2>0.$$

> [!notation]
> - $J$ — population risk Hessian at the start.
> - $\kappa$ — magnitude of its most negative eigenvalue.
> - $P$, $\hat h$ — orthogonal projector onto that eigenspace and negative empirical gradient at the start.

## Remarks

For independent examples from a fixed finite law with differentiable losses, the negative gradient of a single example has mean zero at this point. The expected squared norm above equals the corresponding expectation for one example divided by $n$, by independence. Only one direction in the eigenspace has to receive such a perturbation.
