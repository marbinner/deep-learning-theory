---
type: definition
kind: object
summary: The centred Gaussian process on the inputs whose covariance is the deterministic recursion obtained by propagating the weight and bias variances through the activation, layer by layer.
source: "[[lee2018deep]]"
locator: "Section 2.3, Equations (4)–(6)"
review: draft
---

Take a network that satisfies [[Gaussian initialization of a fully connected network]], with depth $L$, activation $\varphi$ and variances $\sigma_w^2$ and $\sigma_b^2$. Its **neural network Gaussian process** is the centred Gaussian process on the input space whose covariance function $K^{(L)}$ is defined by the recursion

$$K^{(1)}(x, x') = \sigma_b^2 + \sigma_w^2 \, \frac{x^\top x'}{d},$$

and, for $l = 2, \dots, L$,

$$K^{(l)}(x, x') = \sigma_b^2 + \sigma_w^2 \, \mathbb{E}\Bigl[\varphi\bigl(z^{(l-1)}(x)\bigr) \, \varphi\bigl(z^{(l-1)}(x')\bigr)\Bigr],$$

where the expectation is over the centred Gaussian pair $\bigl(z^{(l-1)}(x), z^{(l-1)}(x')\bigr)$ whose covariance matrix is

$$\begin{pmatrix} K^{(l-1)}(x, x) & K^{(l-1)}(x, x') \\ K^{(l-1)}(x', x) & K^{(l-1)}(x', x') \end{pmatrix}.$$

The kernel $K^{(L)}$ depends on the depth, the activation and the two variances, and not on the widths.

```quote
As before, $z^{l}_{i}(x)$ is a sum of i.i.d. random terms so that, as $N_{l}\rightarrow\infty$, any finite collection $\{z^{1}_{i}(x^{\alpha=1}),...,z^{1}_{i}(x^{\alpha=k})\}$ will have joint multivariate Gaussian distribution and $z^{l}_{i}\sim\mathcal{GP}(0,K^{l})$. The covariance is

$\displaystyle\centering K^{l}(x,x^{\prime})\equiv\mathbb{E}\left[z^{l}_{i}(x)z^{l}_{i}(x^{\prime})\right]=\sigma^{2}_{b}+\sigma^{2}_{w}\,\mathbb{E}_{z^{l-1}_{i}\sim\mathcal{GP}(0,K^{l-1})}\left[\phi(z^{l-1}_{i}(x))\phi(z^{l-1}_{i}(x^{\prime}))\right].\@add@centering$

(4)

By induction, the expectation in Equation 4 is over the GP governing $z^{l-1}_{i}$, but this is equivalent to integrating against the joint distribution of only $z^{l-1}_{i}(x)$ and $z^{l-1}_{i}(x^{\prime})$. The latter is described by a zero mean, two-dimensional Gaussian whose covariance matrix has distinct entries $K^{l-1}(x,x^{\prime})$, $K^{l-1}(x,x)$, and $K^{l-1}(x^{\prime},x^{\prime})$. As such, these are the only three quantities that appear in the result. We introduce the shorthand

$\displaystyle\centering K^{l}(x,x^{\prime})=\sigma^{2}_{b}+\sigma^{2}_{w}\,F_{\phi}\Big(K^{l-1}(x,x^{\prime}),\,K^{l-1}(x,x),\,K^{l-1}(x^{\prime},x^{\prime})\Big)\@add@centering$

(5)

to emphasize the recursive relationship between $K^{l}$ and $K^{l-1}$ via a deterministic function $F$ whose form depends only on the nonlinearity $\phi$. This gives an iterative series of computations which can be performed to obtain $K^{L}$ for the GP describing the network’s final output.

For the base case $K^{0}$, suppose $W^{0}_{ij}\sim\mathcal{N}(0,\sigma^{2}_{w}/d_{\text{in}}),b^{0}_{j}\sim\mathcal{N}(0,\sigma^{2}_{b})$; we can utilize the recursion relating $K^{1}$ and $K^{0}$, where

$\displaystyle K^{0}(x,x^{\prime})$
$\displaystyle=\mathbb{E}\left[z^{0}_{j}(x)z^{0}_{j}(x^{\prime})\right]=\sigma^{2}_{b}+\sigma^{2}_{w}\left(\tfrac{x\cdot x^{\prime}}{d_{\text{in}}}\right).$

(6)
```

## Remarks

The recursion is the one that [[lee2018deep]] derive in Section 2.3, shifted by one in the index: they call the input layer $0$ and let $K^0$ be the covariance of the pre-activation of the first hidden layer, so their $K^l$ is this article's $K^{(l+1)}$. [[matthews2018gaussian]] state the same recursion with the same indexing in Lemma 2, where the pre-activation is called the activation; their `C_b` is $\sigma_b^2$ and their `Ĉ_w` is $\sigma_w^2$. The kernel is also called the NNGP kernel or a compositional kernel.

The recursion is deterministic once the depth, the activation and the variances are fixed; the only integration it needs is over a two-dimensional Gaussian, not over the network's weights.