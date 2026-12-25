---
type: assumption
summary: "The output weight of a neuron starts with the sign that lowers the loss once the weight vector points in the hidden direction, and the weight vector starts with a positive overlap with this direction that tends to zero."
axis: initialization
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-25"
about: ["[[Initialization schemes]]", "[[Learning a single neuron]]"]
review: draft
---

A neuron $a\,\varphi(\langle w,x\rangle)$ with the output weight $a$ starts at weights that are not zero, with

$$a_0\,\mathbb{E}[\varphi(\langle w^\star,x\rangle)\,y]>0,\qquad\frac{\langle w^\star,w_0\rangle}{\lVert w_0\rVert}>0,$$

where $w^\star$ is the hidden direction on which the label $y$ depends. Statements are about the limit in which the second number tends to zero, while $a_0$ and $\lVert w_0\rVert$ stay fixed.

> [!notation]
> - $a$ — the output weight, and $a_0$ its value at the start.
> - $w^\star$ — the hidden direction, a unit vector.

## Remarks

- A random start meets the condition on the sign with probability one half. Its overlap has the size $d^{-1/2}$ in the dimension $d$, and it is positive with probability one half. If the label is an even function of the hidden coordinate, the sign of the overlap does not matter.
