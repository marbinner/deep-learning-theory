---
type: assumption
summary: "One scalar parameter gives a quadratic prediction and starts at zero."
axis: [architecture, initialization]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]", "[[Quadratic models of training]]"]
review: draft
---

Take a scalar input and a scalar trainable parameter. The predictor is

$$f_\theta(x)=\theta x+\tfrac12\theta^2,\qquad \theta_0=0.$$

## Remarks

This is a [[Quadratic models of training|model quadratic in the parameter]]. Even from zero its initial derivative depends on the input.
