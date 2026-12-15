---
type: assumption
summary: The first layer is initialized with standard Gaussian weights and the fixed output weights come in opposite-sign pairs, making the network's output zero at initialization.
axis: initialization
source: "[[dandi2024benefits]]"
locator: "Section 2 and Eq. (4)"
review: draft
---

The two-layer network has an even number $m$ of units. The hidden weights are initialized as $w_i^0 \sim \mathcal{N}(0, I_d)$, independently across the $m/2$ paired units, and the output weights are drawn as $a_i \sim m^{-1} \mathcal{N}(0,1)$ for $i \le m/2$. The pairs satisfy

$$a_i = -a_{m-i+1}, \qquad w_i^0 = w_{m-i+1}^0 \quad \text{for every } i \in [m/2],$$

and the output weights remain fixed during training, so only the first layer is trained. The pairing makes the network output zero at initialization.

```quote
For convenience, we further impose the constraint of symmetric initialization common in such analyses (Dandi et al., 2023; Damian et al., 2022). Concretely, we assume that the number of neurons $p$ is even and the weights satisfy at initialization:

$$a_{i}=-a_{p-i+1},\quad\mathbf{w}_{i}^{0}=\mathbf{w}_{p-i+1}^{0}\quad\text{for all }i\in[p/2],$$

(4)

which ensures that the output $f\left(\frac{W^{(t)}\mathbf{z}_{\nu}}{\sqrt{d}}\right)$ equals $0$ at initialization.
For $i,\in[p/2]$, the weights are initialized as $a_{i}\sim\frac{1}{p}\mathcal{N}(0,1),\mathbf{w}_{i}^{(0)}\!\!\sim\!\!\mathcal{N}(0,{\mathbbm{1}}_{d})$
```

> [!notation]
> - $a_i$ — the output weight of unit $i$, fixed during training.

## Remarks

- The source writes the width as `p`; this note writes $m$, as the wiki's notation reserves $p$ for the number of parameters.
- The source's network output is $\sum_j a_j \varphi(\langle w_j,x\rangle/\sqrt d)$ with $a_j$ of scale $1/m$. This is the same function class as the wiki's [[Two-layer network (definition)]] after rescaling the activation by $m$, with the output weights fixed.
- The symmetric pairing is what makes the prediction zero at initialization, so the first gradient step is driven by the target rather than by the initial output. It is the multi-pass analogue of [[Symmetric initialization of a two-layer network]].
