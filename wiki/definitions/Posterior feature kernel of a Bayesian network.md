---
type: definition
kind: quantity
summary: The n by n matrix of average inner products of a hidden layer's activations on the training inputs, and its average over the Bayesian posterior.
source: "[[zavatoneveth2022representation]]"
locator: "Section 2.2, Eq. (4)"
review: draft
---

The **posterior feature kernel** of layer $l$ of a Bayesian network is the $n \times n$ matrix $K^{(l)}$ with entries

$$K^{(l)}_{ij} = \frac{1}{m_l} \, h^{(l)}(x_i)^\top h^{(l)}(x_j), \qquad i, j \in [n],$$

where $h^{(l)}(x)$ is the vector of activations of the $m_l$ units of layer $l$ on the input $x$ and the training inputs are $x_1, \dots, x_n$. It measures how the similarities of the training inputs are represented in that layer. The **posterior average** $\langle K^{(l)} \rangle$ is the matrix of these entries after averaging over the posterior distribution of the parameters, and it is the quantity that the results on this page determine.

> [!notation]
> - $h^{(l)}(x)$ — the vector of activations of the $m_l$ units of hidden layer $l$ on the input $x$.

```quote
[...] The kernel of the limiting GP prior is given by the deterministic limit $K_{\infty}^{(d-1)}$ of the inner product kernel of the postactivations of the final hidden layer,

$$K^{(d-1)}(\mathbf{x},\mathbf{x}^{\prime})\equiv n_{d-1}^{-1}\bm{\psi}(\mathbf{x},\mathcal{W})\cdot\bm{\psi}(\mathbf{x}^{\prime},\mathcal{W}),$$

(4)

multiplied by the prior variance $\sigma_{d}^{2}$
```

## Remarks

- The source calls $K^{(l)}$ the postactivation kernel of layer $l$ and writes the width of layer $l$ as `n_l`; its Eq. (4) defines the kernel of the last hidden layer before the readout, and the same definition is applied to every hidden layer.
- The kernel of the whole network's output includes the variance of the readout weights as a factor, which this definition leaves out; a statement that uses the source's normalization says so.
- The kernel is a quantity of a model at fixed parameters, so it is not a part of the setup and takes no `axis`; what a statement determines about it is named in `quantity`.
- Unlike [[Feature and gradient kernels]], which are measured during a training run and carry a time index, this kernel is averaged over the posterior of a Bayesian model and needs no run.