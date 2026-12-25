---
type: assumption
summary: "The label has a finite variance, and its mean given the input is a fixed function of the coordinate of the input along one hidden direction."
axis: target
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-25"
about: ["[[Information exponent]]", "[[Single-index models]]"]
review: draft
---

There are a unit vector $w^\star\in\mathbb{R}^d$ and a measurable function $g:\mathbb{R}\to\mathbb{R}$ with

$$\mathbb{E}[y\mid x]=g(\langle w^\star,x\rangle),$$

and the label $y$ has a finite variance. Nothing else is asked of the noise $y-g(\langle w^\star,x\rangle)$: its law may depend on the input.

> [!notation]
> - $w^\star$ — the hidden direction, a unit vector.
> - $g$ — the mean of the label as a function of the coordinate of the input along the hidden direction.

## Remarks

- [[Single-index target with additive noise]] is the case of noise that is independent of the input, and [[Labels of plus or minus one whose mean depends on one direction]] that of two label values.
