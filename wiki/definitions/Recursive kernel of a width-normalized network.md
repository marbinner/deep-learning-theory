---
type: definition
kind: object
summary: The kernel of a width-normalized network at its last hidden layer, defined recursively from the input kernel through the activation and its derivative.
source: "[[du2019gradient]]"
locator: "Definition 5.1"
review: draft
---

The **recursive kernel of a width-normalized network** is a kernel $K^{(l)}$ attached to each layer $l$ of a [[Fully connected network with a width-normalized activation|width-normalized network]], and it is the limit, as the width grows, of the kernel that the weights of layer $l$ induce. On the training inputs it is the matrix whose entries are

$$K^{(0)}(x_i, x_j) = x_i^\top x_j,$$

and, with $(u, v)$ a centred Gaussian pair whose covariance is

$$A^{(l)}_{ij} = \begin{pmatrix} K^{(l-1)}(x_i, x_i) & K^{(l-1)}(x_i, x_j) \\ K^{(l-1)}(x_j, x_i) & K^{(l-1)}(x_j, x_j) \end{pmatrix},$$

the entries for the hidden layers are

$$K^{(l)}(x_i, x_j) = \kappa_\varphi\, \mathbb{E}\bigl[\varphi(u)\,\varphi(v)\bigr] \quad \text{for } l = 1, \dots, L-2, \qquad K^{(L-1)}(x_i, x_j) = \kappa_\varphi\, K^{(L-2)}(x_i, x_j)\, \mathbb{E}\bigl[\varphi'(u)\,\varphi'(v)\bigr],$$

where the first expectation is over the pair with covariance $A^{(l)}_{ij}$ and the second over the pair with covariance $A^{(L-1)}_{ij}$. The kernel of the last hidden layer is $K^{(L-1)}$. The matrix $K^{(L-1)}(X, X)$ has entries $K^{(L-1)}(x_i, x_j)$.

> [!notation]
> - $A^{(l)}_{ij}$ — the $2 \times 2$ covariance matrix of the pair of pre-activations at layer $l$ on the inputs $x_i$ and $x_j$.
> - $u$, $v$ — the two centred Gaussian values at which the expectation is taken, one for each of the two inputs.

```quote
The Gram matrix $\mathbf{K}^{(H)}$ is recursively defined as follows,
for $(i,j)\in[n]\times[n]$, and $h=1,\ldots,H-1$

$\displaystyle\mathbf{K}^{(0)}_{ij}=$
$\displaystyle\langle\mathbf{x}_{i},\mathbf{x}_{j}\rangle,$

$\displaystyle\mathbf{A}_{ij}^{(h)}=$
$\displaystyle\begin{pmatrix}\mathbf{K}^{(h-1)}_{ii}&\mathbf{K}^{(h-1)}_{ij}\\
\mathbf{K}^{(h-1)}_{ji}&\mathbf{K}^{(h-1)}_{jj}\end{pmatrix},$

$\displaystyle\mathbf{K}^{(h)}_{ij}=$
$\displaystyle c_{\sigma}\mathbb{E}_{\left(u,v\right)^{\top}\sim N\left(\mathbf{0},\mathbf{A}_{ij}^{(h)}\right)}\left[\sigma\left(u\right)\sigma\left(v\right)\right],$

$\displaystyle\mathbf{K}^{(H)}_{ij}=$
$\displaystyle c_{\sigma}\mathbf{K}^{(H-1)}_{ij}\mathbb{E}_{\left(u,v\right)^{\top}\sim N\left(\mathbf{0},\mathbf{A}_{ij}^{(H-1)}\right)}\left[\sigma^{\prime}(u)\sigma^{\prime}(v)\right].$
```

## Remarks

- The source calls this matrix a Gram matrix and writes it `K^{(H)}`, because it counts the depth as the number $H$ of hidden layers. Here the depth is $L$, counting the output layer, so the source's `K^{(H)}` is $K^{(L-1)}$, the kernel of the last hidden layer.
- It is not the full [[Neural tangent kernel (definition)|neural tangent kernel]] of the network: it is the contribution to the tangent kernel of the weights of the last hidden layer alone. The convergence rate of this page is stated in terms of its smallest eigenvalue.
- The recursion is the one of the [[Neural network Gaussian process]] for the forward pass and the same recursion with the derivative $\varphi'$ for the tangent kernel.
- The source prints the covariance of the last expectation as $A^{(H-1)}_{ij}$, which after reindexing is $A^{(L-2)}_{ij}$; the pre-activations of the last hidden layer have the covariance built from $K^{(L-2)}$, that is $A^{(L-1)}_{ij}$, as Equation (13) and Proposition F.2 show, so the printed index is one too low.
- The source's `c_{\sigma}` is this wiki's $\kappa_\varphi$, and its `\sigma` is $\varphi$.
