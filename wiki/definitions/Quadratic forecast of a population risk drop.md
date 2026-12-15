---
type: definition
summary: "Predict the first population improvement from the empirical gradient and Hessian at initialization, with an optional offset from a stationary reference."
kind: procedure
uses: ["[[Time to a specified drop in population risk]]", "[[Gradient descent (definition)]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Let $\hat v=-\nabla\hat R(\theta_0)$ and $\hat J=\nabla^2\hat R(\theta_0)$ be the negative gradient and Hessian of the sample average loss at the actual start. With the step size of [[Gradient descent (definition)|gradient descent]], compute a sequence of displacements using those **fixed** derivatives,

$$z_0=0,\qquad z_{t+1}=z_t+\eta(\hat v-\hat J z_t).$$

Given a reference point $\bar\theta$ stationary for the population risk, the **anchored** forecast for the population risk drop is

$$\hat\Delta_t=-\tfrac12 z_t^\top\hat Jz_t-\xi^\top\hat Jz_t,\qquad \xi=\theta_0-\bar\theta.$$

The **unanchored** forecast keeps only the quadratic term. It requires no reference point. The **training** forecast uses the same quadratic term and adds $\hat v^\top z_t$ in place of the term involving $\xi$. For any of the three, predict the [[Time to a specified drop in population risk|first passage time]] by the first positive integer at which the forecast equals or exceeds $r$, taking infinity if there is none.

> [!notation]
> - $\hat v$, $\hat J$ — negative sample gradient and sample Hessian at the actual start.
> - $z_t$ — displacement in the affine recurrence.
> - $\bar\theta$, $\xi$ — reference start stationary in the population and actual start minus reference start.
> - $\hat\Delta_t$ — anchored forecast of the population drop.

## Remarks

The anchored expression is the decrease from $\xi$ to $\xi+z_t$ in a quadratic centered at the stationary reference. Using the sample gradient to move the parameters and using it to predict the change of population risk are separate choices. A true stationary reference can have a nonzero sample gradient.
