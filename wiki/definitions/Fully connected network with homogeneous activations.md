---
type: definition
kind: object
summary: A feed-forward network without bias terms whose activation in every layer is homogeneous, so that scaling a layer's weights scales its output.
axis: architecture
source: "[[du2018algorithmic]]"
locator: "Section 2.1"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A **fully connected network with homogeneous activations** of depth $L \ge 2$ is the map

$$f(x;\theta) = W^{(L)} \varphi_{L-1}\bigl( \cdots \varphi_1\bigl( W^{(1)} x \bigr) \cdots \bigr),$$

where $x \in \mathbb{R}^d$ is the input, $W^{(l)} \in \mathbb{R}^{m_l \times m_{l-1}}$ is the weight matrix of layer $l$ with $m_0 = d$, no layer has a bias, and each activation $\varphi_l$ acts coordinate-wise and is homogeneous: $\varphi_l(v) = \varphi_l'(v) \, v$ for every $v$ and every element of the subdifferential $\varphi_l'(v)$ where $\varphi_l$ is not differentiable. The ReLU, the Leaky ReLU and the identity satisfy this.

> [!notation]
> - $v$ — an argument of an activation function, a real number.

```quote
We first formally define a fully connected feed-forward neural network with $N$ ($N\geq 2$) layers. Let $\bm{W}^{(h)}\in\mathbb{R}^{n_{h}\times n_{h-1}}$ be the weight matrix in the $h$-th layer, and define $\bm{w}=(\bm{W}^{(h)})_{h=1}^{N}$ as a shorthand of the collection of all the weights. Then the function $f_{\bm{w}}:\mathbb{R}^{d}\to\mathbb{R}^{p}$ ($d=n_{0},p=n_{N}$) computed by this network can be defined recursively: [...] where each $\phi_{h}$ is an activation function that acts coordinate-wise on vectors. [...] We assume that each $\phi_{h}$ ($h\in[N-1]$) is homogeneous, namely, $\phi_{h}(x)=\phi_{h}^{\prime}(x)\cdot x$ for all $x$ and all elements of the sub-differential $\phi_{h}^{\prime}(\cdot)$ when $\phi_{h}$ is non-differentiable at $x$.
```

## Remarks

- The source writes the number of layers as `N`, the width of layer `h` as `n_h` and the weight matrix as `W^{(h)}`; this page uses $L$, $m_l$ and $W^{(l)}$.
- The source omits the bias terms for simplicity and says its results extend to them; the definition above is the bias-free case in which its theorems are stated.
- A network of this kind is a [[homogeneous network]] of order $L$: scaling every weight by the same positive factor scales its output by that factor to the power $L$.
- The last layer is linear, as in the source: an activation follows each of the first $L-1$ layers, and none follows the last.
