---
type: assumption
summary: "Integrate gradient flow on two fixed time grids until the loss falls below a threshold or the run reaches a specified time."
axis: [algorithm, regime]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Use classical fourth-order Runge–Kutta on the continuous gradient flow, once with step $0.005$ and once with step $0.0025$. Start at time zero and stop on each grid separately at the first point with objective below $10^{-15}$ or at time $125$, whichever comes first.

## Remarks

Check the stopping condition and read out threshold crossings at grid points without interpolation. The two runs compare numerical step sizes for the same flow.
