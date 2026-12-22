---
type: assumption
summary: The sizes of the initial weights form a strict hierarchy, in which every later layer and the readout are vanishingly small compared with each layer before them, for fixed data and a fixed architecture.
axis: initialization
source: "[[dandi2026deep]]"
locator: "Appendix A, Assumption 1, Eqs. (24) and (25)"
review: draft
---

Let $\alpha_l = \max_i \lVert w^{(l)}_i(0) \rVert$ be the size of the initial weights of layer $l = 1, \dots, L$, where $w^{(l)}_i(t)$ is the vector of incoming weights of unit $i$ after $t$ steps of the training of its layer, and let $\alpha_{L+1}$ be the norm of the readout. The data, the architecture and the activation are fixed, and the sizes tend to zero in such a way that every later one vanishes relative to every earlier one:

$$\frac{\alpha_m}{\alpha_l} \to 0 \qquad \text{for all } 1 \le l < m \le L + 1 .$$

> [!notation]
> - $\alpha_l$ — the size of the initial weights of layer $l$: the largest norm of the incoming weights of one of its units; $\alpha_{L+1}$ is the norm of the readout.

```quote
Thus later hidden layers, and the final readout, vanish on a strictly smaller asymptotic scale than the layer currently being trained. The hierarchy is used below in a scale-counting sense: every replacement of a later-layer quantity by its leading initialization-scale term carries at least one additional factor from some $\alpha_{m}$ with $m>\ell$.
```

## Remarks

- This is stronger than starting all layers at one small scale. It makes the output of the network, and with it the influence of the untrained layers, small compared with every power that the analysis of a layer keeps.
- The initializations in common use give all hidden layers comparable scales and do not satisfy it.
