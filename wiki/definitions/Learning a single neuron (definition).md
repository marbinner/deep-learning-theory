---
type: definition
kind: object
aliases: [Single neuron model, Single-neuron model]
summary: "A single activation applied to an affine function of the input, with a weight vector and an optional bias."
axis: architecture
source: "[[guo2024agnostic]]"
locator: "Section 1, Eq. (1)"
models: ["[[Learning a single neuron]]"]
review: draft
---

A **single neuron** with activation $\varphi : \mathbb{R} \to \mathbb{R}$ is the function

$$f_{w,c}(x) = \varphi(w^\top x + c), \qquad x \in \mathbb{R}^d,$$

with weight vector $w \in \mathbb{R}^d$ and bias $c \in \mathbb{R}$. When the bias is absent, the neuron is **bias-free** and has the form $f_w(x) = \varphi(w^\top x)$. The function class of the model system is the set of these functions for a fixed activation $\varphi$ and varying parameters; a learning problem fixes the activation and may restrict the bias or the norm of $w$.

```quote
A ReLU neuron has two parameters—a vector $w\in\mathbb{R}^{d}$ and a bias $b\in\mathbb{R}$—and acts on an input $x\in\mathbb{R}^{d}$ via

$$\sigma(\left<x,w\right>+b),\text{ where for all }z\in\mathbb{R},\sigma(z)=\max\{z,0\}.$$
```

> [!notation]
> - $c$ — the bias of the single neuron. The source writes it `b`; this wiki uses the letter `b` for the bias vector of a layer.
> - $z$ — an argument of the activation.

## Remarks

- The source writes the activation as `σ` and introduces the neuron for the ReLU; this note writes the activation as $\varphi$ and allows any fixed activation, with the ReLU being the case $\varphi(z) = \max(z,0)$ ([[guo2024agnostic]], Section 1).
- [[soltanolkotabi2017learning]], [[frei2020agnostic]] and [[yehudai2020learning]] write the neuron without a bias, as $x \mapsto \sigma(w^\top x)$; that is the case $c = 0$ here and is recorded separately as [[Bias-free single neuron]].
- The definition describes the function class only. The objective, the data distribution and the algorithm are separate parts of a setup that the statements of the model name themselves.
