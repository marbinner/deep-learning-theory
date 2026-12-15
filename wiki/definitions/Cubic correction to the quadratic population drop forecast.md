---
type: definition
summary: "Use the third derivative of the sample loss to correct both the risk along a linearized trajectory and the change in the trajectory itself."
kind: procedure
uses: ["[[Quadratic forecast of a population risk drop]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Use the displacement $z_t$, training Hessian $\hat J$ and anchored score $\hat\Delta_t$ of the [[Quadratic forecast of a population risk drop|quadratic forecast]]. Let $\hat T=\nabla^3\hat R(\theta_0)$ be the third derivative of the sample loss at the actual start. Put

$$q_t=-\tfrac12 z_t^\top\hat Jz_t,\qquad
\hat\nu_t=\max\left\{1,1+\frac{2\eta q_t}{\lVert z_t\rVert^2}\right\},\qquad
c_t=\hat T[z_t,z_t,z_t]/6,$$

using $\hat\nu_t=1$ at zero displacement. Define three forecasts of the population risk drop.

- The **risk-only** correction gives $\hat\Delta_t-c_t$.
- The **full cubic** correction gives $\hat\Delta_t+h_t$ where $h_t=-(1+3/\hat\nu_t)c_t$.
- The **positive continuation** replaces $q_t+h_t$ in the last expression by $\sqrt{q_t^2+h_t^2}+h_t$ when $q_t>0$, giving
  $$\hat\Delta_t-q_t+\sqrt{q_t^2+h_t^2}+h_t.$$
  When $q_t\le0$ use $\hat\Delta_t$ alone.

For each score, predict the [[Time to a specified drop in population risk|first passage time]] by the first positive integer update at which the score reaches or exceeds the desired drop. Take infinity in the absence of a crossing.

> [!notation]
> - $\hat T$, $q_t$, $c_t$ — third derivative of the training loss at the actual start, unanchored quadratic drop and cubic term of the training loss along the forecast displacement.
> - $\hat\nu_t$, $h_t$ — estimated growth factor and full cubic correction.

## Remarks

The positive continuation keeps the offset term $\hat\Delta_t-q_t$ separate. Positivity refers only to the replacement for $q_t+h_t$. The total forecast can be negative. All three use the same affine recurrence and the same derivatives at the start.
