---
type: definition
kind: quantity
summary: The number of layers over which the mean squared error signal backpropagated to a layer changes by a factor e, which is minus one over the logarithm of the slope of the correlation map.
source: "[[schoenholz2017deep]]"
locator: "Section 4, eqs. (15) and (16)"
uses: ["[[Correlation of two inputs after l layers]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **gradient depth scale** $\xi_\nabla$ of a random network at initialization is the number of layers over which the mean squared error signal carried back to a layer changes by a factor $\mathrm{e}$:

$$\tilde q^{(l)} = \tilde q^{(L)}\, \mathrm{e}^{-(L-l)/\xi_\nabla}, \qquad \xi_\nabla^{-1} = -\log \chi_1 ,$$

where $\tilde q^{(l)}$ is the average over the units of layer $l$ of the squared error signal $\partial \mathcal{L}/\partial z^{(l)}_j$, $\tilde q^{(L)}$ is the same quantity at the output layer, and $\chi_1$ is the slope of the [[Correlation of two inputs after l layers|correlation map]] at a correlation of one. The scale is positive in the ordered phase, where the error signal shrinks with every layer passed backwards, and negative in the chaotic phase, where it grows.

```quote
Since $\chi_{1}$ depends only on the asymptotic $q^{*}$ it follows that for constant width networks we expect eq. 15 to again have an exponential solution with,

$$\tilde{q}_{aa}^{\ l}=\tilde{q}_{aa}^{\ L}e^{-(L-l)/\xi_{{}_{\nabla}}}\hskip 48.0pt\xi_{{}_{\nabla}}^{-1}=-\log\chi_{1}.$$

(16)

Note that here $\xi_{{}_{\nabla}}^{-1}=-\log\chi_{1}$ both above and below the transition. It follows that $\xi_{{}_{\nabla}}$ can be both positive and negative. We conclude that there should be three distinct regimes for the gradients.
```

> [!notation]
> - $\xi_\nabla$ — the gradient depth scale: the number of layers over which the backpropagated error signal changes by a factor $\mathrm{e}$.
> - $\tilde q^{(l)}$ — the average squared backpropagated error signal at layer $l$.

## Remarks

- The slope $\chi_1$ is declared in [[Correlation of two inputs after l layers]], which this note names; [[schoenholz2017deep]] introduce it there as Eq. (5), with the same definition.
- [[schoenholz2017deep]] write the error signal of unit $j$ of layer $l$ as `\delta^l_j` and its mean square as `\tilde{q}_{aa}^{l}`, and write the loss of one example as `E`; the wiki writes the mean square as $\tilde q^{(l)}$ and the training objective as $\mathcal{L}$.
- The definition is for networks of constant width. For unequal widths the source's recurrence carries the ratio of the widths of adjacent layers, and the scale is not a function of $\chi_1$ alone.
- The scale is signed: a negative value means that the error signal grows as it is propagated backwards, which is what the source calls exploding gradients.
