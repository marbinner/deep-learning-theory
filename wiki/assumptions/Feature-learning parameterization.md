---
type: assumption
summary: The weights are independent standard Gaussians, each layer's pre-activations are divided by the square root of the width below, and the output is divided by the square root of the width times a scale that sets how far the parameters move.
axis: [architecture, initialization]
source: "[[bordelon2022self]]"
locator: "Section 2, Eq. (1)"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The **feature-learning parameterization** of a fully connected network is the parameterization in which the weights at initialization are independent standard Gaussians, every layer's pre-activations are divided by the square root of the width of the layer below, and the output is divided by the square root of the width and by a positive scale $\gamma$.

A network of $L$ hidden layers of one common width $m$, with $m_0 = d$ inputs and no biases, has pre-activations and output

$$h^{(1)}(x)=\frac{1}{\sqrt{d}}W^{(0)}x,\qquad h^{(l+1)}(x)=\frac{1}{\sqrt{m}}W^{(l)}\varphi\bigl(h^{(l)}(x)\bigr),\qquad f(x;\theta)=\frac{1}{\gamma\sqrt{m}}\,w^\top\varphi\bigl(h^{(L)}(x)\bigr),$$

where $\varphi$ is twice differentiable and acts entrywise, and $w$ is the output weight vector. Every entry of $W^{(0)}, \dots, W^{(L-1)}$ and of $w$ is an independent draw from $\mathcal{N}(0,1)$.

> [!notation]
> - $h^{(l)}(x)$ — the vector of pre-activations of layer $l$ on the input $x$.
> - $\gamma$ — the scale of the output: a positive constant that divides the output, and whose square is the learning rate of the gradient flow.

```quote
Our theory applies to infinite-width networks, both fully-connected and convolutional. For notational ease we will relegate convolutional results to later sections. For input $\bm{x}_{\mu}\in\mathbb{R}^{D}$, we define the hidden pre-activation vectors $\bm{h}^{\ell}\in\mathbb{R}^{N}$ for layers $\ell\in\{1,...,L\}$ as

$\displaystyle f_{\mu}=\frac{1}{\gamma\sqrt{N}}\bm{w}^{L}\cdot\phi(\bm{h}^{L}_{\mu})\ ,\quad\bm{h}^{\ell+1}_{\mu}=\frac{1}{\sqrt{N}}\bm{W}^{\ell}\phi(\bm{h}^{\ell}_{\mu})\ ,\quad\bm{h}^{1}_{\mu}=\frac{1}{\sqrt{D}}\bm{W}^{0}\bm{x}_{\mu},$

(1)
where $\bm{\theta}=\text{Vec}\{\bm{W}^{0},...,\bm{w}^{L}\}$ are the trainable parameters of the network and $\phi$ is a twice differentiable activation function. [...] Each of the trainable parameters are initialized as Gaussian random variables with unit variance $W^{\ell}_{ij}\sim\mathcal{N}(0,1)$.
```

## Remarks

- The source writes the width as `N`, the input dimension as `D`, the activation as `\phi`, and the number of layers as `L`, counting the hidden layers from one; this note uses $m$, $d$, $\varphi$ and $L$ in the same way.
- The source writes the output weight as `w^L`; this note writes it $w$, so its initialized matrices are $W^{(0)},\dots,W^{(L-1)}$ and $w$.
- The source calls this an equivalent parameterization to the maximal update parameterization, and shows that its field theory at $\gamma_0 = 1$ recovers the stochastic process that the tensor programs analysis derives (Section 1.1; Appendix N.6).
- The scale $\gamma$ is what interpolates between the two regimes: at $\gamma_0 = 0$ the parameters barely move and the network is its kernel, and at $\gamma_0$ of order one they move by amounts of order one (Section 2, Eq. (4)).
- The source also treats networks of varying widths by layer, trainable biases, several output channels and convolutions (Appendices D.8, H, I and G); this note states the fully connected case of the main text.
