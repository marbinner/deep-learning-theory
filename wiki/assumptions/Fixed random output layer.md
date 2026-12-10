---
type: assumption
aliases: [Fixed random output layer, Frozen readout layer]
summary: The output weights of a two-layer network start from independent random signs and stay fixed, and only the hidden-layer weights are trained.
axis: initialization
source: "[[liu2022provable]]"
locator: "Section 3.2"
review: draft
---

The output layer $\mathbf{a}$ of the two-layer network is drawn with its entries independent, each equal to $1$ or $-1$ with equal probability, and stays at that value throughout training; only the hidden-layer weights $W$ are trained. The hidden-layer weights are drawn from the standard normal distribution, $w^r \sim \mathcal{N}(0, I_d)$.

```quote
The parameters follow the random initialization scheme as $\mathbf{w}^{r}\sim\mathcal{N}(0,\textit{I}_{d})$ and $a^{r}\sim Rademacher(1/2)$ for any $r\in[m]$. [...] we keep the output layer $\mathbf{a}$ fixed after initialization and only optimize the weight matrix $\mathbf{W}$ through minimizing the square loss
```

> [!notation]
> - $\mathbf{a}$ — the output layer of the two-layer network, whose entries are drawn independently as $1$ or $-1$ with equal probability; the source writes the entries `a^r` and the whole layer $\mathbf{a}$.
> - $r$ — the index over the $m$ units of the hidden layer; $w^r$ is the hidden-layer weight vector of unit $r$, drawn from the standard normal distribution.

## Remarks

- The source draws the output weights from a Rademacher law, $\pm 1$ with equal probability, and keeps them fixed; the hidden-layer weights are Gaussian and trained. This is the initialization of [[liu2022provable]], which follows the settings of the works it cites.
- [[Gaussian first layer with a fixed second layer of random signs]] states the same scheme for a two-layer network trained by gradient descent; this note is the initialization as [[liu2022provable]] state it, with the standard normal hidden layer and the square loss.
- Fixing the output layer means only that the trained parameters are the hidden-layer weights $W$; the analysis stays in the linearization for a different reason, that the width bound keeps the parameters within $O(1/\sqrt{m})$ of their initialization, so the network's activation patterns barely change during training.
