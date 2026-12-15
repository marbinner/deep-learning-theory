---
type: assumption
summary: "Fit the first coordinate vector with unit label and observe the limiting output on the second coordinate vector."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

In input dimension $d\ge2$, the entire training sample is $x_1=e_1$, $y_1=1$. The fixed test input is $x'=e_2$, with no test label assumed.

> [!notation]
> - $e_i$ — standard coordinate vector in input space.

## Remarks

Only the first coordinate of each hidden weight can move in a bias-free two-layer network trained on this sample.
