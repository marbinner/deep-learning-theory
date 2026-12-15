---
type: assumption
summary: "The initial predictor fits every example except the first."
axis: initialization
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Require $f_0(x_1)\ne y_1$ and $f_0(x_i)=y_i$ for all $2\le i\le n$.

## Remarks

This condition is observable from the initial predictions on the training sample. It makes no restriction on how the model subsequently fits each example.
