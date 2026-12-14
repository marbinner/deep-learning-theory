---
type: definition
kind: object
axis: architecture
summary: "A layer that keeps several versions of its parameters as experts, sends each input to one of them through a router, and returns the output of the selected expert."
source: "[[clark2022unified]]"
locator: "Section 2.1, Routing a single layer"
review: draft
---

A layer is **routed** $E$ ways when the layer keeps $E$ versions of its parameters, one per expert, and a router chooses for each input which version to use. With the computation of the $i$-th expert $e_i$ and the router's choice $\rho(x)$, the layer returns

$$h(x) = e_{\rho(x)}(x),$$

and, when the router selects several experts at once, the sum of their outputs (the weighting form of Section 3.1 multiplies each by its router score). A network is a mixture of experts, or a routed network, when some of its layers are routed and the rest is shared: the parameters of the shared part and of one expert are the parameters that process one token, and the others are held for the inputs that the other experts receive.

> [!notation]
> - $E$ — the number of experts.
> - $e_i$ — the computation of expert $i$.
> - $\rho(x)$ — the expert, or the set of experts, that the router selects for the input $x$.
> - $h(x)$ — the output of the routed layer on the input $x$.
> - $p_{\mathrm{act}}$ — the active parameters: the number of parameters that process one token. For a routed layer with one expert per token it is the number in one expert, and for a dense network it is the number in the whole network.

```quote
The core idea of a routed layer is that multiple versions of the parameters are kept, and a per-input decision on which version to use is made. To route a layer $f_{\theta}$ in $E$ ways, we start by creating $E$ separate versions of the parameters $\theta$ ($\{\theta_{1},...\theta_{E}\}$) where $f$ using the $i$-th version of the parameters ($f_{i}\triangleq f_{\theta_{i}}$) is termed the i-th Expert. To determine which expert to pick given the input, we introduce an additional router function $\rho:\mathbb{R}^{M}\to\left[1,E\right]$ associated to the layer, typically a small network itself, with parameters $\varphi$. The routed form $h$ of $f$ is then given by $h(x)\triangleq f_{\rho(x)}(x)$.
```

## Remarks

- The source writes the computation of expert $i$ as `f_i` and the router's parameters as `\varphi`; this note writes the expert $e_i$ and leaves the router's parameters unnamed, because $f$ is the model's function and $\varphi$ its activation in this wiki.
- The total number of parameters of a routed network is the number of active parameters plus the parameters of the experts that a token does not reach, so it grows with $E$ while the compute needed for one token does not. That separation is what the scaling laws of this page are about.
- The source routes every other feed-forward layer of a decoder-only Transformer, with the same number of experts in every routed layer. A layer may instead send a token to several experts and add their weighted outputs; the scaling laws on this page are for the case in which each token reaches one expert, or a number of experts fixed as the model grows.
- The routing rule is a condition of its own, and the papers on this page use different ones: [[Switch routing]] in the [[Switch Transformer]], and [[Expert choice routing]] of [[zhou2022mixture|Zhou et al. 2022]] in [[krajewski2024scaling]].
