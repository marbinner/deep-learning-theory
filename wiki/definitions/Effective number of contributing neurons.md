---
type: definition
kind: quantity
summary: The reciprocal of the sum of squared shares of the neurons, where each share is proportional to the norm of that neuron's predictions on the sample.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

For an output that sums the predictions of $m$ neurons, let $v_j$ be the vector of predictions of neuron $j$ on the sample, including its output weight. Write $C_j=\lVert v_j\rVert$. When at least one $C_j$ is positive, the **effective number of contributing neurons** is

$$N_{\mathrm{eff}}=\frac{\left(\sum_j C_j\right)^2}{\sum_j C_j^2}.$$

It is one if only a single unit contributes, and $k$ if exactly $k$ units have equal positive norms and the others have zero norm. The statistic measures relative sizes before cancellation. Two units that predict opposite vectors of equal norm count as two even when their sum vanishes.

> [!notation]
> - $v_j$ — the vector of predictions of neuron $j$ on the sample, including its output weight.
> - $C_j$ — Euclidean norm of the predictions of neuron $j$ on the sample.
> - $N_{\mathrm{eff}}$ — the effective number of contributing neurons.
