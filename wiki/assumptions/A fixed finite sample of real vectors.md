---
type: assumption
axis: data
summary: The input consists of a nonempty finite list of fixed real vectors of a common dimension, allowing repeats.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Fix positive integers $n,d$ and a list $x_1,\ldots,x_n\in\mathbb R^d$. The list and both dimensions stay fixed as the initialization scale varies. Each occurrence has weight $1/n$. This permits repetitions, rank deficiency and any relative size of $n$ and $d$.
