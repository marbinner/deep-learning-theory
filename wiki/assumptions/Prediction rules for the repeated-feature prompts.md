---
type: assumption
summary: "The comparison fixes each rule across prompts. It allows a finite gradient schedule from zero, Gaussian linear prediction with positive noise variance, or copying the label of a nearest example."
axis: [algorithm, initialization]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[In-context learning]]", "[[Distinguishing inference algorithms in context]]"]
review: draft
---

Use one of the following rules on both [[Two orthogonal inputs with repeated labels in a prompt|three-example prompts]].

- **Gradient descent.** Initialize a linear predictor at zero and take a fixed finite sequence of full gradient steps on half the **sum** of squared errors. Each step size is in $[0,1/2]$ and at least one is positive.
- **Bayesian prediction.** Return the posterior mean of the query label in a linear model with weight prior $\mathcal{N}(0,I_2)$ and independent Gaussian label noise of variance $\sigma^2>0$. Treat each occurrence as a separate observation.
- **Nearest neighbor.** Copy the label of any example minimizing Euclidean distance to the query.

## Remarks

The step sizes and their number, or the prior and noise variance, are fixed across the two prompts. A schedule chosen from the observed multiplicities would be a different rule.
