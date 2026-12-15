---
type: definition
kind: object
summary: A feed-forward ReLU network of bounded width, depth and weight magnitude whose weights lie on a fixed binary grid, together with the functions it realizes.
axis: architecture
source: "[[ou2024three]]"
locator: "Definition 1.1 and Eqs. (2), (4)-(6)"
review: draft
---

For positive integers $a,\kappa,m,L$ and input and output dimensions $d$ and $c$, let $\mathbb{Q}_{\kappa}^{a} = (-2^{a+1},2^{a+1}) \cap 2^{-\kappa}\mathbb{Z}$ be the set of base-two numbers with $a+1$ binary digits before the binary point and $\kappa$ digits after it, each representable by $a+\kappa+2$ bits including the sign. A **quantized ReLU network class** $\mathcal{R}_{\kappa}^{a}((d,c),m,L)$ is the set of functions realized by all feed-forward [[Rectified linear activation|ReLU]] network configurations with input dimension $d$, output dimension $c$, width at most $m$, depth at most $L$, and every coefficient of every weight matrix and bias vector in $\mathbb{Q}_{\kappa}^{a}$. On the interval, where $d=c=1$, the class is written $\mathcal{R}_{\kappa}^{a}(m,L)$.

```quote
A neural network configuration $\Phi$ is a sequence of matrix-vector tuples [...] where $A_{i}\in\mathbb{R}^{N_{i}\times N_{i-1}}$, $b_{i}\in\mathbb{R}^{N_{i}}$, $i=1,\dots,L$. We refer to $N_{i}$ as the width of the $i$-th layer, $i=0,\dots,L$ and call the tuple $(N_{0},\dots,N_{L})$ the architecture of the network configuration. [...] Regarding the value sets of the network weights, we will typically consider sets of the form [...] for some $a,b\in\mathbb{N}$, which is the set of all base-$2$ quantized numbers with $a+1$ digits before and $b$ digits after the binary point. Each element in $\mathbb{Q}^{a}_{b}$ can hence be described by $a+b+2$ bits, taking into account that we need one bit to encode the sign, and we have $|\mathbb{Q}^{a}_{b}|\leq 2^{a+b+2}$. To simplify notation, we shall write [...] and will, as before, allow omission of the argument $(d,d^{\prime})$ whenever $(d,d^{\prime})=(1,1)$.
```

> [!notation]
> - $a$ — the number of binary digits before the binary point of the fixed-point grid; the source writes it `a`.
> - $\kappa$ — the number of binary digits after the binary point of the fixed-point grid, called the precision; the source writes it `b`.
> - $\mathbb{Z}$ — the integers.
> - $\mathbb{Q}_{\kappa}^{a}$ — the fixed-point grid of numbers with $a+1$ digits before and $\kappa$ digits after the binary point; the source writes it `Q_b^a`.
> - $\mathcal{R}_{\kappa}^{a}((d,c),m,L)$ — the class of functions realized by the quantized ReLU networks of width at most $m$ and depth at most $L$ whose weights lie in $\mathbb{Q}_{\kappa}^{a}$.
> - $c$ — the output dimension of the network; the source writes it `d'`.

## Remarks

- The source writes the width as `W` and the precision as `b`; this wiki writes the width as $m$ and the precision as $\kappa$ because $b$ is reserved for the bias vector and $W$ is a weight matrix in the registry.
- The source allows a separate bound on the magnitude of the weights; here the grid $\mathbb{Q}_{\kappa}^{a}$ already bounds every coefficient by $2^{a+1}$, and the classes in the statements use $a=1$ or leave the bound implicit.
- The activation is the [[Rectified linear activation|rectified linear activation]] $\varphi(x)=\max\{x,0\}$ applied entrywise, and the output layer is a linear map. Only the weights and biases are quantized; the intermediate activations are exact real numbers at this definition.
