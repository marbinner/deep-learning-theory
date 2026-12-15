---
type: definition
summary: "A two-layer scalar network with trainable biases whose activation has a linear odd part."
kind: object
axis: architecture
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]"]
review: draft
---

For a scalar activation whose difference satisfies $\varphi(z)-\varphi(-z)=c_0 z$ with some constant $c_0$, take a scalar predictor with one hidden layer and no output bias,

$$g(x)=\frac{1}{\sqrt m}\sum_{j=1}^m a_j\varphi(z_j(x)+b_j),
\qquad z_j(x)=w_j^\top x/\sqrt d.$$

Here $b_j$ is the hidden bias of unit $j$ and all parameters are trainable.

> [!notation]
> - $g$, $a_j$ — predictor and readout weight of unit $j$.
> - $z$, $c_0$ — scalar activation argument, indexed for a unit's scaled input before the bias, and coefficient in the activation difference.

## Remarks

When all the biases vanish, $g(x)-g(-x)$ is a linear form in the input. This includes the [[ReLU]] case on the [[Two-layer networks on a rotated Boolean cube|rotated Boolean cube]], here with the scaling fixed to specify gradient descent.
