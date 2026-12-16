---
type: assumption
aliases: [NTK parametrization]
summary: Weights and biases are initialized independently from a normal distribution, and each weight matrix is divided by the square root of its input width.
axis: initialization
source: "[[jacot2018neural]]"
locator: "Section 2"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A fully connected network of depth $L$ has weight matrices $W^{(l)} \in \mathbb{R}^{m_l \times m_{l-1}}$ and biases $b^{(l)} \in \mathbb{R}^{m_l}$, with every entry drawn independently from $\mathcal{N}(0, 1)$ at initialization. Each weight matrix enters the network divided by the square root of the width of its input layer, so that

$$f(x; \theta) = \frac{1}{\sqrt{m_{L-1}}} W^{(L)} \varphi\Bigl( \cdots \varphi\Bigl( \frac{1}{\sqrt{m_0}} W^{(1)} x + \beta\, b^{(1)} \Bigr) \cdots \Bigr) + \beta\, b^{(L)}.$$

```quote
In this article, we consider fully-connected ANNs with layers numbered from $0$ (input) to $L$ (output), each containing $n_{0},\ldots,n_{L}$ neurons, and with a Lipschitz, twice differentiable nonlinearity function $\sigma:\mathbb{R}\to\mathbb{R}$, with bounded second derivative [...] In our setup, the parameters are initialized as iid Gaussians $\mathcal{N}(0,1)$. [...] The dimension of the parameter space is $P=\sum_{\ell=0}^{L-1}(n_{\ell}+1)n_{\ell+1}$: the parameters consist of the connection matrices $W^{(\ell)}\in\mathbb{R}^{n_{\ell}\times n_{\ell+1}}$ and bias vectors $b^{(\ell)}\in\mathbb{R}^{n_{\ell+1}}$ for $\ell=0,...,L-1$. [...] $\displaystyle\tilde{\alpha}^{(\ell+1)}(x;\theta)$ $\displaystyle=\frac{1}{\sqrt{n_{\ell}}}W^{(\ell)}\alpha^{(\ell)}(x;\theta)+\beta b^{(\ell)}$ where the nonlinearity $\sigma$ is applied entrywise. The scalar $\beta>0$ is a parameter which allows us to tune the influence of the bias on the training. [...] The factors $\frac{1}{\sqrt{n_{\ell}}}$ are key to obtaining a consistent asymptotic behavior of neural networks as the widths of the hidden layers $n_{1},...,n_{L-1}$ grow to infinity.
```

> [!notation]
> - $\beta$ — the scale of the bias: the bias of each unit has variance $\beta^2$.

## Remarks

- The source states the scaling of the initialization and of the forward pass and nothing more: it sets no condition on the learning rate. It works in continuous time (Section 3) and uses a learning rate of $1.0$ in its experiments (Remark 1). The clause that the learning rate is held fixed as the widths grow is this wiki's own addition, for the parameterization as it is used in discrete time; [[lee2019wide]] support it: under this parameterization a learning rate scale is universal irrespective of network width, and training dynamics match the standard parameterization's for a layer-dependent scaling of the learning rate.
- Its own scaling is the one this note defines: the parameters are initialised $\mathcal{N}(0,1)$ and each layer's weights are divided by $\sqrt{n_\ell}$, so the variance of a weight of layer $\ell$ is $1/m_{\ell-1}$, the input width included; Remark 1 of the source contrasts this with the LeCun initialization $W^{(\ell)}_{ij} \sim \mathcal{N}(0, 1/n_\ell)$ without the forward-pass factor. [[noci2021precise]] use the same parameterization for equal widths, with the first-layer variance left at one and a factor two in the later layers: $\sigma_1^2 = 1$ and $\sigma_\ell^2 = 2/m$ for $\ell \ge 2$, the ReLU second moment; this wiki's $\sigma_w^2 = 2$ is that convention.
- The source writes `\beta` for the scale of the bias and takes $\beta = 0.1$ in its experiments; setting $\beta = 1$ gives the standard bias of variance one.
- The source's `n_\ell` is this wiki's $m_\ell$, and its layer $0$ is the input.
- [[lee2019wide]] call this the NTK parameterization and note that it normalizes the backward pass as well as the forward pass. They show that its predictions and training dynamics are those of a standard parameterization up to a width-dependent scaling of the learning rate for each parameter tensor.
