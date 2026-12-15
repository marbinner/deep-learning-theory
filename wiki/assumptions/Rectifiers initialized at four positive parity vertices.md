---
type: assumption
summary: "Four ReLU units have initial incoming weights equal to the four sign triples with product one."
axis: [architecture, initialization]
assumes: ["[[Hidden units with a linear odd part]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]"]
review: draft
---

In the scaling of [[Hidden units with a linear odd part]] use $d=3$, $m=4$ and [[ReLU]], with derivative zero at zero. Initialize the four incoming weights at the four sign patterns of length three with product $+1$, one per unit. This condition leaves the initial readout and biases unspecified.
