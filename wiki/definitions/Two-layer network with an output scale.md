---
type: definition
kind: object
aliases: [Scaled sum of two-layer networks]
summary: A map from parameters to functions that is the output scale times the sum of $m$ activations of linear functions of the input, the form in which the source states the scaling criterion for two-layer networks.
axis: architecture
source: "[[chizat2019lazy]]"
locator: "Section 1.2"
models: ["[[Two-layer network]]"]
review: draft
---

Fix $m, d \in \mathbb{N}$, an output scale $\alpha(m) > 0$ and a smooth activation $\varphi$. The **two-layer network with an output scale** is the map $h_m$ from the parameters $w = (\theta_1, \dots, \theta_m)$, each $\theta_i \in \mathbb{R}^d$, to functions, given by

$$h_m(w) = \alpha(m) \sum_{i=1}^{m} \varphi(\theta_i) ,$$

where the activation $\varphi$ acts on the whole parameter of one unit, so that the output on an input $x$ is the scale times the sum of the $m$ activations of linear functions of $x$. When $\varphi(\theta)$ is the output of one unit of a two-layer network, the parameter $\theta$ collects the input weights and the output weight of the unit, and with the bias recovered by fixing the last coordinate of the input to $1$ the number of parameters is $p = m (d+1)$ (Appendix A.2 of [[chizat2019lazy]]). The setting covers the case of two-layer neural networks, whose unit output is an output weight times an activation of a linear function of the input ([[Two-layer network (definition)|two-layer network]]).

> [!notation]
> - $\alpha$ — the scale of the output: the factor by which the output of the model is multiplied before the loss is applied.
> - $h$ — the model: a map from the parameters to the output that the loss is applied to.

```quote
For $m,d\in\mathbb{N}$, consider functions $h_{m}:(\mathbb{R}^{d})^{m}\to\mathcal{F}$ of the form

$$h_{m}(w)=\alpha(m)\sum_{i=1}^{m}\phi(\theta_{i}),$$

where $\alpha(m)>0$ is a normalization, $w=(\theta_{1},\dots,\theta_{m})$ and $\phi:\mathbb{R}^{d}\to\mathcal{F}$ is a smooth function. This setting covers the case of two-layer neural networks (see Appendix A.2).
```

## Remarks

- The unit parameter $\theta_i$ collects the whole parameter of one unit; a network whose unit output is an output weight times an activation of a linear function of the input is covered by taking $\varphi(\theta)$ to be that output as a function of $\theta$, which the source's Appendix A.2 makes explicit for two-layer networks.
- The output scale $\alpha(m)$ may depend on the width $m$: [[Large output scale]] is the condition that the output scale is large for a model whose output enters the objective multiplied by a scale, and this definition is the family of models over which the scaling criterion of [[Inverse relative scale]] is computed in [[Sum of two-layer networks with an output scale reaches the lazy regime]].
- The source writes the unit parameter as `θ_i` and the scale as `\alpha(m)`, and its activation `φ`; in this wiki $m$ is the width, $\alpha$ the output scale and $\varphi$ the activation, so the symbols carry over unchanged.