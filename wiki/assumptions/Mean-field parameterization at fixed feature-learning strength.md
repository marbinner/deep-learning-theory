---
type: assumption
aliases: [Mean-field parameterization, muP parameterization]
summary: The weights are independent standard Gaussians, each hidden layer's pre-activations are divided by the square root of the width below, and the output by the width times a fixed feature-learning strength.
axis: initialization
source: "[[bordelon2023dynamics]]"
locator: "Section 2, Eq. (1)"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A fully connected network of $L$ hidden layers, all of one width $m$, with $d$ inputs and no biases, has the pre-activations $h^{(l+1)}(x)=\frac{1}{\sqrt{m}}\,W^{(l)}\varphi\bigl(h^{(l)}(x)\bigr)$ of the layers below the first, $h^{(1)}(x)=\frac{1}{\sqrt{d}}\,W^{(0)}x$ for the first, and the output

$$f(x;\theta)=\frac{1}{\gamma\, m}\, w^\top \varphi\bigl(h^{(L)}(x)\bigr),$$

where $\varphi$ acts entrywise and $w$ is the output weight vector, and every entry of $W^{(0)}, \dots, W^{(L-1)}$ and of $w$ is an independent draw from $\mathcal{N}(0,1)$. The scale $\gamma$ controls how strongly the features are learned: large $\gamma$ gives rich feature-learning dynamics, and the limit $\gamma \to 0$, or $\gamma$ scaling as a negative power of the width, gives lazy learning in which no feature is learned. The source calls this parameterization equivalent to maximal update parameterization, and says it extends to convolutional, recurrent and attention layers.

```quote
where $\gamma$ is a scale factor that controls feature learning strength, with large $\gamma$ leading to rich feature learning dynamics and the limit of small $\gamma\to 0$ (or generally if $\gamma$ scales as $N^{-\alpha}$ for $\alpha>0$ as $N\to\infty$, NTK parameterization corresponds to $\alpha=\frac{1}{2}$) gives lazy learning where no features are learned [4, 7, 9].
```

> [!notation]
> - $\gamma$ — the feature-learning strength of the parameterization: the output is divided by it and by the width, and the learning rate below is scaled by its square.
> - $h^{(l)}(x)$ — the vector of pre-activations of layer $l$ on the input $x$, as in [[Feature and gradient kernels]].

## Remarks

- This is the parameterization in which the source computes the finite-width fluctuations. It differs from the [[NTK parameterization]] in the power of the width the output is divided by, and from the [[Mean-field scaling|mean-field scaling]] of a two-layer network, which fixes the output scale to the inverse width without a free strength parameter.
- The source writes the width as `N` and the input dimension as `D`; this wiki writes them $m$ and $d$.
- It is the same scaling as the [[Infinite width at a fixed feature-learning strength|infinite-width limit at fixed feature-learning strength]] of [[bordelon2022self]], up to the constant that relates $\gamma$ to $\gamma_0$: there the width and $\gamma$ go to infinity together with $\gamma_0 = \gamma/\sqrt{m}$ fixed, and here the width is finite and $\gamma$ is fixed, the quantity the fluctuations are expanded around.