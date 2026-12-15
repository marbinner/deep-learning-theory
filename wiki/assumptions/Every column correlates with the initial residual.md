---
type: assumption
summary: "Every training input column has nonzero inner product with the vector of labels minus initial predictions."
axis: initialization
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Given training inputs $X$ and labels $y$, admit only starts for which every coordinate of

$$X^\top(y-f_0(X))$$

is nonzero. Here $f_0(X)$ is the vector of initial predictions on the training inputs.

## Remarks

No uniform lower bound on the absolute correlations is required. The condition depends only on the training data and the initial function.
