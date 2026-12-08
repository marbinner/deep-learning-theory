---
type: definition
aliases: [EMC]
summary: The largest number of training samples on which a training procedure still reaches approximately zero training error.
source: "[[nakkiran2021deep]]"
locator: "Definition 1"
about: ["[[Double descent]]"]
review: draft
---

A *training procedure* $\mathcal{T}$ takes a set $S$ of labelled training samples and returns a classifier $\mathcal{T}(S)$. Its **effective model complexity** with respect to a data distribution $\mathcal{D}$ and a tolerance $\epsilon > 0$ is

$$\mathrm{EMC}_{\mathcal{D}, \epsilon}(\mathcal{T}) = \max \left\{ n : \mathbb{E}_{S \sim \mathcal{D}^n} \left[ \mathrm{Error}_S(\mathcal{T}(S)) \right] \le \epsilon \right\},$$

where $\mathrm{Error}_S(M)$ is the mean error of the model $M$ on the training samples $S$.

## Remarks

- The procedure includes everything that affects the result: the architecture, its size, the optimizer and the length of training. Training for longer or widening the network both raise the effective model complexity.
- The source has no principled way to choose $\epsilon$ and uses $\epsilon = 0.1$ in its experiments.
