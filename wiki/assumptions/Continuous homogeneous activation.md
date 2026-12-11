---
type: assumption
summary: The activation of every layer is continuous and homogeneous, so that it satisfies the identity that turns a gradient into a synaptic saliency.
axis: architecture
source: "[[tanaka2020pruning]]"
locator: "Section 4, Theorem 1"
review: draft
---

The activation $\varphi$ of every layer is a continuous function of one real variable and is homogeneous: for every $v$ and every element $\varphi'(v)$ of its subdifferential where it is not differentiable,

$$\varphi(v) = \varphi'(v) \, v .$$

The rectifier, the leaky rectifier and the identity satisfy this. The source uses the identity in the proof of the conservation law of [[Synaptic saliency]], where the derivative of the output with respect to a weight factors through the activation of the unit.

> [!notation]
> - $v$ — an argument of the activation function, a real number.

```quote
For a feedforward neural network with continuous, homogeneous activation functions, $\phi(x)=\phi^{\prime}(x)x$, (e.g. ReLU, Leaky ReLU, linear), the sum of the synaptic saliency for the incoming parameters (including the bias) to a hidden neuron ($\mathcal{S}^{\text{in}}=\langle\frac{\partial\mathcal{R}}{\partial\theta^{\text{in}}},\theta^{\text{in}}\rangle$) is equal to the sum of the synaptic saliency for the outgoing parameters from the hidden neuron ($\mathcal{S}^{\text{out}}=\langle\frac{\partial\mathcal{R}}{\partial\theta^{\text{out}}},\theta^{\text{out}}\rangle$).
```

## Remarks

- The source writes the activation as `φ` and states the condition as `φ(x)=φ'(x)x`; this page keeps $\varphi$ and states it for every element of the subdifferential, because the rectifier is not differentiable at zero.
- The condition holds for a network with or without bias terms. The source includes the bias among the incoming parameters of a unit.
- [[Fully connected network with homogeneous activations]] is a network whose activations meet this condition and whose biases are zero; this note is the condition on the activation alone.
