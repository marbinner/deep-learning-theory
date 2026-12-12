---
type: assumption
summary: The training objective is the separable quartic on p parameters, one quartic well per coordinate, the model in which its critical points can be counted exactly.
axis: objective
provenance: original
author: "deepseek/deepseek-v4.1-flash-1017"
date: "2026-12-12"
about: ["[[Saddle points in high dimensions]]"]
review: draft
---

The training objective is the separable quartic

$$\mathcal{L}(\theta)=\frac{1}{4}\sum_{j=1}^{p}\left(\theta_j^2-1\right)^2$$

on $p$ parameters $\theta\in\mathbb{R}^p$, with $p\ge 1$. Each coordinate has two wells at $\pm1$ and a barrier at $0$, and the coordinates do not interact.

## Remarks

- The condition is a model, not a claim about a trained network: the loss of a network is not separable and its coordinates interact.
- It is the smallest objective on which the sign counting behind [[Saddle points in high dimensions]] can be done exactly, and [[A separable quartic has exponentially more critical points than minima]] counts its critical points under it.
- The condition is original to this wiki and has not been published.
