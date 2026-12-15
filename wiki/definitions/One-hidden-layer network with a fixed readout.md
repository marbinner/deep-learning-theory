---
type: definition
kind: object
summary: A one-hidden-layer network whose readout vector is fixed to half entries one over the square root of the width and half minus it, and only the input weights are trained.
axis: architecture
source: "[[li2019gradient]]"
locator: "Section 1.2, Eq. (1.2)"
models: ["[[Two-layer network]]"]
review: draft
---

A **one-hidden-layer network with a fixed readout** of width $m$ maps an input $x \in \mathbb{R}^d$ to

$$f(W, x) = v^\top \varphi(Wx),$$

where $\varphi$ applies entrywise an activation with bounded first and second derivatives, $|\varphi'(z)|, |\varphi''(z)| \le \Gamma$, and the readout $v \in \mathbb{R}^m$ is fixed: half of its entries are $1/\sqrt m$, the other half $-1/\sqrt m$, and one entry is zero when the width is odd. Only the input weight matrix $W^{(1)} \in \mathbb{R}^{m \times d}$ is trained. The source fixes the readout "to simplify exposition" and shows that training only $W^{(1)}$ is sufficient for robust learning (Section 1.2 of [[li2019gradient]]). The definition states no lower bound on $\Gamma$: the model section of [[li2019gradient]] assumes only an upper bound on the first two derivatives of the activation, and a bound of at least one is a condition of Theorem 2.2 of [[li2019gradient]] alone.

> [!notation]
> - $v$ — the fixed readout vector.
> - $z$ — a scalar input of the activation.
> - $\Gamma$ — the bound on $|\varphi'|$ and $|\varphi''|$.

```quote
We consider a network with one hidden layer that maps $\mathbb{R}^{d}$ to $\mathbb{R}$. Denoting the number of hidden nodes by $k$, this network is characterized by an activation function $\phi$, input weight matrix $\bm{W}\in\mathbb{R}^{k\times d}$ and output weight vector $\bm{v}\in\mathbb{R}^{k}$. In this work, we will fix output $\bm{v}$ to be a unit vector where half the entries are $1/\sqrt{k}$ and other half are $-1/\sqrt{k}$ to simplify exposition. [...] We will only optimize over the weight matrix $\bm{W}$ which contains most of the network parameters and will be shown to be sufficient for robust learning.
```

## Remarks

- The source writes the width as `k` and the activation as `\phi`; this note writes the width $m$, the wiki's symbol, and the activation $\varphi$, the wiki's spelling.
- The network has one output, and the labels are scalars in $[-1, 1]$; the prediction is compared with the class labels by the nearest value, as in [[Ground-truth label function]].
- The fixed readout is a condition on the architecture: a result that holds for this network holds under this definition, and nobody writes an assumption that repeats it.