---
type: definition
kind: object
family: activation
formula: "\\sin(z)"
smooth: yes
monotone: no
bounded: yes
positively-homogeneous: no
polynomial: no
gated: no
aliases: [SIREN activation, Sinusoidal activation, Sine nonlinearity]
summary: "The activation that takes the sine of its input, applied after the affine map of each layer; the nonlinearity of the sinusoidal representation networks of Sitzmann et al. 2020."
axis: architecture
source: "[[sitzmann2020implicit]]"
locator: "Section 3.1, Equation 4"
review: draft
---

**The sine activation** is the activation

$$\varphi(z) = \sin(z),$$

the sine applied to each entry of the input vector. [[sitzmann2020implicit|Sitzmann et al. 2020]] introduce it as the nonlinearity of their sinusoidal representation networks, or SIRENs, fully connected networks in which every layer applies the affine map $W^{(l)} x + b^{(l)}$ and then the sine component-wise, so that

$$x_i \mapsto \varphi(W^{(i)} x_i + b^{(i)})$$

in each layer $i$. The weights act as angular frequencies and the biases as phase offsets, and the paper's initialization draws the weights of the hidden layers uniformly and sets a first-layer frequency $\omega_0 = 30$; the derivative of a SIREN is itself a SIREN, since the derivative of the sine is a cosine, a phase-shifted sine, which the paper reads as the reason these networks represent the derivatives of signals. The function is smooth and bounded, since $-1 \le \sin(z) \le 1$; it is not monotone, it is not a polynomial, it scales neither its input nor its output, and it is not gated: it takes a single projection of the input, not a product of two.

> [!notation]
> - $z$ — one input to the activation function: a real number.
> - $\omega$ — the frequency of a sine wave.

```quote
We propose siren, a simple neural network architecture for implicit neural representations that uses the sine as a periodic activation function:

$$\Phi\left(\mathbf{x}\right)=\mathbf{W}_{n}\left(\phi_{n-1}\circ\phi_{n-2}\circ\ldots\circ\phi_{0}\right)\left(\mathbf{x}\right)+\mathbf{b}_{n},\quad\mathbf{x}_{i}\mapsto\phi_{i}\left(\mathbf{x}_{i}\right)=\sin\left(\mathbf{W}_{i}\mathbf{x}_{i}+\mathbf{b}_{i}\right).$$

(4)

Here, $\phi_{i}:\mathbb{R}^{M_{i}}\mapsto\mathbb{R}^{N_{i}}$ is the $i^{th}$ layer of the network. It consists of the affine transform defined by the weight matrix $\mathbf{W}_{i}\in\mathbb{R}^{N_{i}\times M_{i}}$ and the biases $\mathbf{b}_{i}\in\mathbb{R}^{N_{i}}$ applied on the input $\mathbf{x}_{i}\in\mathbb{R}^{M_{i}}$, followed by the sine nonlinearity applied to each component of the resulting vector.
```

## Remarks

- The source writes the activation inside the network of Equation 4, with `\phi_i` the $i$-th layer applied component-wise to `W_i x_i + b_i`; the wiki writes the activation itself as $\varphi$ applied to its input $z$, and $W^{(l)}$ and $b^{(l)}$ the weight matrix and bias of layer $l$ (see [[Notation for data and models]]). The source's `M_i` and `N_i` are the input and output dimensions of layer $i$.
- The boundedness is of the function alone: the source does not say that a network of sine units has bounded output; its last affine layer scales the composition without bound.
- The function is periodic with period $2\pi$, which none of the other activations of the catalogue is; its derivative is the cosine, so every derivative of a SIREN is a phase-shifted SIREN, as Section 3.1 states and the supplement proves.
- The source motivates it against [[ReLU|rectified linear unit]] networks, which are piecewise linear and have zero second derivative, and against tanh and softplus, whose derivatives the source says are not well behaved: it uses periodic activations because a SIREN and its derivatives are all SIRENs, so the derivatives can be supervised with complicated signals.
- `monotone`, `positively-homogeneous`, `polynomial` and `gated` are read off the function: the sine decreases and increases alternately, $\sin(2z) \ne 2\sin(z)$, it is not a polynomial, and it takes one projection of the input rather than a product of two, in the sense of the catalogue.
