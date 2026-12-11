---
type: definition
kind: object
family: normalization
summary: "A normalization layer that divides the summed inputs of a layer by their root mean square, without subtracting the mean, and rescales each by a learned gain."
axis: architecture
source: "[[zhang2019root]]"
locator: "Section 4, Eq. (4)"
variant-of: "[[Layer normalization (definition)]]"
normalizes-over: features
centres: false
learned-scale: true
learned-shift: false
batch-statistics: false
review: draft
---

**RMSNorm** (root mean square layer normalization) is a normalization layer that divides the summed inputs of a layer by their root mean square, without subtracting their mean, and multiplies each by a gain learned with the rest of the network. With $a \in \mathbb{R}^m$ the summed inputs of a layer on one example and $m$ its width,

$$\operatorname{RMS}(a) = \sqrt{\frac{1}{m}\sum_{j=1}^{m} a_j^2}, \qquad \bar a_j = \gamma_j \frac{a_j}{\operatorname{RMS}(a)},$$

where $\gamma_j$ is the gain of unit $j$ and $\bar a_j$ replaces $a_j$ in the layer. It differs from [[Layer normalization (definition)]] in that the mean of the summed inputs is not subtracted, and the two coincide when that mean is zero.

```quote
We propose RMSNorm which only focuses on re-scaling invariance and regularizes the summed inputs simply according to the root mean square (RMS) statistic: [...] Intuitively, RMSNorm simplifies LayerNorm by totally removing the mean statistic in Eq. (3) at the cost of sacrificing the invariance that mean normalization affords. When the mean of summed inputs is zero, RMSNorm is exactly equal to LayerNorm. Although RMSNorm does not re-center the summed inputs as in LayerNorm, we demonstrate through experiments that this property is not fundamental to the success of LayerNorm, and that RMSNorm is similarly or more effective.
```

> [!notation]
> - $a$ — the summed input of a layer, before normalization.
> - $\operatorname{RMS}$ — the root mean square of the summed inputs of a layer: the square root of the mean of their squares.
> - $\gamma_j$ — the gain of unit $j$ in the normalization, learned.
> - $\bar a_j$ — the normalized value of unit $j$, which replaces $a_j$ in the layer.

## Remarks

- The root mean square is homogeneous of degree one, so the output of the normalization is unchanged when the whole weight matrix or the input of the layer is scaled by a positive factor; it is not unchanged under a shift of the inputs or weights, because the mean is not subtracted ([[zhang2019root]], Section 4.1).
- The source writes the number of summed inputs as `n`, which is the number of training examples in this wiki, so the note writes the width $m$. It writes the normalized value as $\bar a_i$ and the gain as `g`, which the note writes $\bar a_j$ and $\gamma_j$ as in [[Layer normalization (definition)]]; it writes the normalization itself as $\text{RMS}$.
- Partial RMSNorm, or pRMSNorm, estimates the root mean square from the first `p` per cent of the summed inputs rather than from all of them, and keeps the same invariance properties; the source reports that this estimate is biased and that it trains well at `p` set to 6.25% in practice ([[zhang2019root]], Section 5).
- The source's general form adds the layer's bias $b^{(l)}$ after the normalized value and before the activation (Eq. (5)); it is the bias that the layer has without the normalization (Eq. (1)), not a shift that the normalization adds ([[zhang2019root]], Section 3 and Section 4).
- The source's Table 1 records that RMSNorm is invariant to re-scaling of the whole weight matrix, of the dataset and of a single training case, and not to re-centering of the weight matrix or the dataset, nor to re-scaling of an individual weight vector ([[zhang2019root]], Section 4.1).