---
type: result
summary: Under gradient flow on the training loss alone in a fully connected network with homogeneous activations and no biases, the difference between the squared norms of the weights into and out of every unit is constant in time.
rigor: proved
kind: theorem
provenance: published
source: "[[du2018algorithmic]]"
locator: "Theorem 2.1"
assumes: ["[[Fully connected network with homogeneous activations]]", "[[Gradient flow (definition)]]", "[[Loss differentiable in the prediction]]", "[[No explicit regularization]]"]
independent-of: [data, target, initialization, regime]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Balancedness and conservation laws]]"]
review: draft
---

Let the network be a [[fully connected network with homogeneous activations]] of depth $L \ge 2$, and train it by [[Gradient flow (definition)|gradient flow]] on the [[No explicit regularization|training loss alone]]: a loss that is [[Loss differentiable in the prediction|differentiable in the prediction]], with no penalty on the parameters. Then for every layer $l \in [L-1]$ and every unit $i \in [m_l]$,

$$\frac{\mathrm{d}}{\mathrm{d}t}\left( \bigl\lVert W^{(l)}_{i,:} \bigr\rVert^2 - \bigl\lVert W^{(l+1)}_{:,i} \bigr\rVert^2 \right) = 0 \qquad \text{for almost every } t \ge 0 ,$$

where $W^{(l)}_{i,:}$ is row $i$ of $W^{(l)}$, the weights into unit $i$ of layer $l$, and $W^{(l+1)}_{:,i}$ is column $i$ of $W^{(l+1)}$, the weights out of that unit. The difference of the two squared norms is therefore the same at every time: if the incoming and outgoing weights of a unit have the same norm at initialization, they have the same norm throughout training.

> [!notation]
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

```quote
Theorem 2.1 (Balanced incoming and outgoing weights at every neuron) . For any $h\in[N-1]$ and $i\in[n_{h}]$, we have

$$\frac{\mathrm{d}}{\mathrm{d}t}\left(\|\bm{W}^{(h)}[i,:]\|^{2}-\|\bm{W}^{(h+1)}[:,i]\|^{2}\right)=0.$$

(6)

Note that $\bm{W}^{(h)}[i,:]$ is a vector consisting of network weights coming into the $i$-th neuron in the $h$-th hidden layer, and $\bm{W}^{(h+1)}[:,i]$ is the vector of weights going out from the same neuron. Therefore, Theorem 2.1 shows that gradient flow exactly preserves the difference between the squared $\ell_{2}$-norms of incoming weights and outgoing weights at any neuron.
```

## Proof

In the source, Theorem 2.1. The proof differentiates the two squared norms along the flow and applies the sharp chain rule of differential inclusions for tame functions. The derivative with respect to a weight of layer $l+1$ is the activation of the unit times one vector, and the derivative with respect to a weight of layer $l$ is the inner product of the unit's outgoing weights with the same vector, times $\varphi_l'(v) \, v$ at the unit's input; homogeneity makes that product the activation itself, so the two derivatives are equal and the difference of the squared norms is constant.

## Remarks

- The source writes the depth as `N`, the width of layer `h` as `n_h`, the weight matrix as `W^{(h)}`, and the flow as a differential inclusion with Clarke's subdifferential, because a ReLU network is not differentiable in its weights at the kinks of its activation. This page uses $L$, $m_l$ and $W^{(l)}$ and the same differential inclusion; the statement holds for almost every $t$ for that reason. The source assumes a differentiable loss, which this note records as [[Loss differentiable in the prediction]], and the objective is the average (4) of the per-example losses with no penalty, the "without any explicit regularization" of its abstract, which this note records as [[No explicit regularization]].
- Summing the statement over the units of a layer gives the layer-wise version: the difference of the squared Frobenius norms $\lVert W^{(l)} \rVert_{\mathrm{F}}^2 - \lVert W^{(l+1)} \rVert_{\mathrm{F}}^2$ is constant (Corollary 2.1 of the source). For a linear activation between the two layers the stronger statement that $W^{(l)} W^{(l)\top} - W^{(l+1)\top} W^{(l+1)}$ is constant holds (Theorem 2.2).
- The statement is exact for gradient flow only. With a positive step size the difference changes, and the source's experiments on a three-layer ReLU network report it staying small rather than constant over 10,000 iterations (Section 4).
- It says nothing about the values of the norms themselves: the flow can make both grow without bound, as it does on a separable classification problem ([[Gradient flow increases the smoothed normalized margin on a homogeneous network]]), and it does not say that the flow converges.
