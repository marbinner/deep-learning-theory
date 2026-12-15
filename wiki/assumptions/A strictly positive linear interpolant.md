---
type: assumption
summary: "The training labels can be fitted with a strictly positive linear coefficient on every input coordinate."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Fix real training inputs $X\in\mathbb{R}^{n\times d}$, labels $y$ and a probe $x'\in\mathbb{R}^d$ independently of width. Require a vector $\rho\in\mathbb{R}^d$ such that

$$X\rho=y,\qquad \rho_j>0\quad(1\le j\le d).$$

> [!notation]
> - $\rho$ — one fixed strictly positive interpolating vector.

## Remarks

Columns may have negative entries and may be linearly dependent. Strict positivity concerns a feasible linear predictor.
