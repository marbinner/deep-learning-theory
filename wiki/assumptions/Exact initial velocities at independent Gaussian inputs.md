---
type: assumption
summary: "At independent standard Gaussian inputs observe the exact first time derivative of the initial predictor."
axis: regime
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Draw $N$ inputs $z_i$ independently from $\mathcal{N}(0,I_d)$, independently of any previously fixed network parameters. Give their locations and the exact scalar velocities

$$\left.\frac{\mathrm{d} f_t(z_i)}{\mathrm{d}t}\right|_{t=0},
\qquad 1\le i\le N.$$

These inputs do not enter the training objective.

> [!notation]
> - $N$, $z_i$ — number of velocity measurements and the input at measurement $i$.

## Remarks

A uniform guarantee requires a single draw of inputs to work for every admissible pair of starts. For prediction from a fixed start only its competitors have to be considered after the draw. The two orders of quantifiers can give different requirements.
