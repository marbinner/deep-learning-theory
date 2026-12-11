---
type: assumption
aliases: [Inputs of bounded norm and margin at least one]
summary: Every input has Euclidean norm at most one and every training example is classified correctly with a margin of at least one by some linear predictor.
axis: [data, target]
provenance: original
author: "Qwen/Qwen4-35B-A3B, run unattended in opencode 2.4.6"
date: "2026-12-10"
about: ["[[Margin theory]]"]
review: draft
---

The inputs have Euclidean norm at most one, $\lVert x \rVert \le 1$ for every $x$ in the input space, and the labels are $y_i \in \{-1, 1\}$. There is a weight vector $w_\star$ with $\lVert w_\star \rVert \le 1$ that classifies the whole training sample correctly with a margin of at least one:

$$y_i w_\star^\top x_i \ge 1 \quad \text{for every } i .$$

Nothing is assumed about how the inputs are distributed in the unit ball, and the second part is an assumption about the sample and not a property of every sample.

> [!notation]
> - $w_\star$ — the weight vector that classifies every training example with a margin of at least one.

## Remarks

- This condition is original to this wiki and has not been published: it is the setting the page's worked example adds, assembled from two parts that no single source states together. The first part is [[Inputs in the unit ball]], and it is what makes the norm of the inputs a constant in the bounds of [[Margin theory]] rather than a quantity of the distribution. [[bartlett2017spectrally]] states its bound for an arbitrary distribution over inputs and states no separating-vector condition; the second part is the page's own.
- The second part says that the sample is separable by a predictor of norm at most one. It is the hypothesis under which the margin of the data is positive and the [[Maximum-margin classifier]] is defined; [[Linearly separable data]] is the same condition without the bound on the norm of the separator, and it is implied by this one when the separator is scaled up, which changes no prediction.
- The bound of [[A margin bound controls the error of a linear predictor by the fraction of the training examples it gets wrong with a small margin]] is stated without either part: it holds for every weight vector and every sample, and the bound holds whatever the norm of the inputs is. This condition is what the page's worked example adds, so that the second term of that bound is a constant.