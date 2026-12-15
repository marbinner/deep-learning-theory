---
type: definition
kind: procedure
summary: "A procedure that propagates axis-aligned lower and upper bounds on activations through a feed-forward network to bound its logits over an l-infinity perturbation ball."
source: "[[gowal2019effectiveness]]"
locator: "Section 3, Eqs. (5)–(8)"
review: draft
---

Let a network satisfy [[Feedforward network with affine layers and monotone element-wise activations]] and let its layers be written $z^{(l)} = h_l(z^{(l-1)})$, with $z^{(0)}$ the input and $z^{(L)}$ the vector of logits. For an input $x$ and a radius $\varepsilon > 0$, **interval bound propagation** (IBP) computes coordinate-wise bounds

$$\underline{z}^{(l)} \le z^{(l)} \le \overline{z}^{(l)}$$

on every activation reachable from an input inside the $\ell_\infty$ ball of radius $\varepsilon$ around $x$. The bounds start at $\underline{z}^{(0)} = x - \varepsilon \mathbf{1}$ and $\overline{z}^{(0)} = x + \varepsilon \mathbf{1}$. For an affine layer $h_l(z) = W z + b$, the midpoint $\mu^{(l-1)} = (\overline{z}^{(l-1)} + \underline{z}^{(l-1)})/2$ and half-width $\rho^{(l-1)} = (\overline{z}^{(l-1)} - \underline{z}^{(l-1)})/2$ propagate as

$$\mu^{(l)} = W \mu^{(l-1)} + b, \qquad \rho^{(l)} = \lvert W \rvert \rho^{(l-1)},$$

with $\lvert W \rvert$ the entry-wise absolute value, giving $\underline{z}^{(l)} = \mu^{(l)} - \rho^{(l)}$ and $\overline{z}^{(l)} = \mu^{(l)} + \rho^{(l)}$. For an element-wise increasing activation $h_l$, the bounds are $\underline{z}^{(l)} = h_l(\underline{z}^{(l-1)})$ and $\overline{z}^{(l)} = h_l(\overline{z}^{(l-1)})$. The resulting bounds on the output logits give an upper bound on the worst-case difference between any two logits over the perturbation ball.

> [!notation]
> - $z^{(l)}$ — the output of layer $l$ of the network, with $z^{(0)}$ its input and $z^{(L)}$ its vector of logits; $\underline{z}^{(l)}$ and $\overline{z}^{(l)}$ are its coordinate-wise lower and upper bounds over the perturbation ball.
> - $h_l$ — the function of layer $l$, either an affine map or an element-wise activation.
> - $\mu^{(l)}$ — the midpoint of the interval bounds on $z^{(l)}$.
> - $\rho^{(l)}$ — the half-width of the interval bounds on $z^{(l)}$.
> - $\varepsilon$ — the radius of the $\ell_\infty$ perturbation ball around the input.

```quote
For the affine layers (e.g., fully connected layers, convolutions) that can be represented in the form $h_{k}(z_{k-1})=Wz_{k-1}+b$, solving the optimization problems (5) can be done efficiently with only two matrix multiplies:

$\displaystyle\mu_{k-1}$
$\displaystyle=\frac{\overline{z}_{k-1}+\underline{z}_{k-1}}{2}$

(6)

$\displaystyle r_{k-1}$
$\displaystyle=\frac{\overline{z}_{k-1}-\underline{z}_{k-1}}{2}$

$\displaystyle\mu_{k}$
$\displaystyle=W\mu_{k-1}+b$

$\displaystyle r_{k}$
$\displaystyle=|W|r_{k-1}$

$\displaystyle\underline{z}_{k}$
$\displaystyle=\mu_{k}-r_{k}$

$\displaystyle\overline{z}_{k}$
$\displaystyle=\mu_{k}+r_{k}$

[...] where $|\cdot|$ is the element-wise absolute value operator.
Propagating bounds through any element-wise monotonic activation function (e.g., ReLU, tanh, sigmoid) is trivial.
Concretely, if $h_{k}$ is an element-wise increasing function, we have:

$\displaystyle\underline{z}_{k}$
$\displaystyle=h_{k}(\underline{z}_{k-1})$

(7)

$\displaystyle\overline{z}_{k}$
$\displaystyle=h_{k}(\overline{z}_{k-1})$

[...] Finally, the upper and lower bounds of the output logits $z_{K}$ can be used to construct an upper bound on the solution of (4):

$$\underset{\underline{z}_{K}(\epsilon)\leq z_{K}\leq\overline{z}_{K}(\epsilon)}{\maximize}c^{\textsf{T}}z_{K}+d$$

(8)

Overall, the adversarial specification (3) is upper-bounded by $\overline{z}_{K,y}(\epsilon)-\underline{z}_{K,y_{\textrm{true}}}(\epsilon)$. It corresponds to an upper bound on the worst-case logit difference between the true class $y_{\textrm{true}}$ and any other class $y$.
```

## Remarks

- The source writes the perturbation radius as `\epsilon` (its notation is kept in the quote); the wiki writes $\varepsilon$. The source writes the half-width as `r_{k-1}`, which is written $\rho^{(l)}$ here because the wiki uses that letter for the certified radius.
- The procedure is an incomplete verifier: when the upper bound on the worst-case violation is below zero the specification is proved, and when it is not, the procedure does not certify the input either way. The source notes that its computational cost is comparable to two forward passes through the network.
