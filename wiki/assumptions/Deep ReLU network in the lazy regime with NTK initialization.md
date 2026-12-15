---
type: assumption
summary: "A depth-L fully connected ReLU network of width m with NTK initialization, trained on the logistic loss by SGD that stays within a ball of radius omega around the initialization."
assumes: ["[[NTK normalization with a weight scale of sqrt 2]]", "[[Logistic loss]]", "[[Stochastic gradient descent (definition)]]"]
source: "[[zhu2023benign]]"
locator: "Section 2.2, Section 2.3 and Theorem 1"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The model is a depth-$L$ fully connected ReLU network with scalar output and width $m$ on the hidden layers,

$$h_{i,0} = x_i, \qquad h_{i,l} = \varphi(W_l h_{i,l-1}) \ \text{for } l \in [L-1], \qquad f(x_i; W) = W_L h_{i,L-1},$$

with the [[Rectified linear activation|ReLU activation]] $\varphi = \max(0, x)$, initialized with the [[NTK normalization with a weight scale of sqrt 2|NTK initialization]]: the entries of $W_1$ and of the hidden weights $W_l$ are i.i.d. $\mathcal{N}(0, 2/m)$ and those of the output layer $W_L$ are i.i.d. $\mathcal{N}(0, 1)$. The network is trained on the [[Logistic loss|logistic loss]] by [[Stochastic gradient descent (definition)|SGD]], one sample drawn at each step, with a fixed step size $\alpha \gtrsim L^{-2}(\log m)^{-5/2}$, and the parameters stay within the $\omega$-neighborhood of the initialization in the Frobenius norm, $\lVert W'_l - W_l \rVert_{\mathrm{F}} \le \omega$ for every layer, with the step size and $\omega \le O(L^{-9/2}(\log m)^{-3})$ as Theorem 1 of the source requires.

```quote
We focus on the typical depth-$L$ fully-connected ReLU neural networks with scalar output, width $m$ on the hidden layers and $n$ training data, $\forall i\in[n]$:

$$\begin{matrix}\bm{h}_{i,0}=\bm{x}_{i};\\
\\
\bm{h}_{i,l}=\phi(\bm{W}_{l}\bm{h}_{i,l-1});\quad\forall l\in[L-1];\\
\\
f(\bm{x}_{i};\bm{W})=\bm{W}_{L}\bm{h}_{i,L-1};\\
\\
\end{matrix}$$

(1)
```

> [!notation]
> - $h_{i,l}$ — the pre-activation of layer $l$ on the input $x_i$; the source writes it in bold as `\bm{h}_{i,l}`.
> - $\omega$ — the radius of the ball around the initialization that the parameters stay in; the source writes it in bold as `\bm{\omega}` in one place and as `\omega` elsewhere.
> - $\mathrm{F}$ — the Frobenius norm of a matrix, in $\lVert \cdot \rVert_{\mathrm{F}}$; the source writes the subscript upright.
> - $\alpha$ — the step size of the gradient descent.

## Remarks

- This is the model and the training of [[zhu2023benign]] Sections 2.2 and 2.3; its Theorem 1 holds under it together with [[Bounded inputs of a deep ReLU network]] and [[Neural tangent kernel separated between the classes]].
- The source calls this the lazy training regime: the parameters stay within a ball of radius $\omega$ around the initialization in the Frobenius norm, so the network stays near its linearization and the feature map is the one at initialization (Section 3 of the source). The step size and the radius $\omega$ are the constants Theorem 1 states, not conditions of Sections 2.2 and 2.3.
- The source writes the weights, the pre-activations and the activation in bold; this wiki writes them upright, and writes the activation $\varphi$ where the source writes `\phi`. The step size $\alpha$ and the depth $L$ and width $m$ are the wiki's reserved symbols, so this note does not declare them. The neighborhood is defined with the Frobenius norm in the source's Definition 2.