---
type: assumption
summary: A fully connected network whose weights and biases are independent Gaussian, with the weight variance of each layer scaled by the width of the layer below it.
axis: [architecture, initialization]
source: "[[lee2018deep]]"
locator: "Section 2.1"
architectures: ["[[Multilayer perceptron]]"]
implies: ["[[Gaussian initialization with the first layer's variance free]]"]
review: draft
---

The network has $L$ layers, with $m_0 = d$ inputs, widths $m_1, \dots, m_{L-1}$ in the hidden layers and $m_L$ outputs. Its pre-activations are

$$z^{(1)}(x) = W^{(1)} x + b^{(1)}, \qquad z^{(l)}(x) = W^{(l)} \varphi\bigl(z^{(l-1)}(x)\bigr) + b^{(l)} \quad (l = 2, \dots, L),$$

with $z^{(0)}(x) = x$ the input, and its output is $f(x) = z^{(L)}(x)$. The weights and biases are independent, with

$$W^{(l)}_{ij} \sim \mathcal{N}\Bigl(0, \frac{\sigma_w^2}{m_{l-1}}\Bigr), \qquad b^{(l)}_i \sim \mathcal{N}(0, \sigma_b^2),$$

for every $i$ and $j$, and $\varphi$ is applied entrywise. Here $\sigma_w^2$ is the variance of a weight before the factor $1/m_{l-1}$, and $\sigma_b^2$ is the variance of a bias.

> [!notation]
> - $z^{(l)}(x)$ — the pre-activation of layer $l$ on the input $x$; $z^{(0)}(x) = x$, and $z^{(L)}(x)$ is the output of the network.

## Remarks

The scaling $1/m_{l-1}$ keeps the variance of the pre-activations from growing with the width, and both sources use it for the layers after the first. [[matthews2018gaussian]] write the variance of the weights of layer $l$ as `C_w^(l) = Ĉ_w^(l) / m_{l-1}` for $l \ge 2$ and leave the first layer's variance `C_w^(1)` free; here the first layer's variance is $\sigma_w^2/d$, so the two agree when `C_w^(1) = σ_w^2/d`. [[lee2018deep]] write `N_l` for the width $m_l$.