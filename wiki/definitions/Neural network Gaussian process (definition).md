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

## Remarks

The recursion is the one that [[lee2018deep]] derive in Section 2.3, shifted by one in the index: they call the input layer $0$ and let $K^0$ be the covariance of the pre-activation of the first hidden layer, so their $K^l$ is this article's $K^{(l+1)}$. [[matthews2018gaussian]] state the same recursion with the same indexing in Lemma 2, where the pre-activation is called the activation; their `C_b` is $\sigma_b^2$ and their `Ĉ_w` is $\sigma_w^2$. The kernel is also called the NNGP kernel or a compositional kernel.

The recursion is deterministic once the depth, the activation and the variances are fixed; the only integration it needs is over a two-dimensional Gaussian, not over the network's weights.