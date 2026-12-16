---
type: assumption
summary: "For every non-degenerate decoder there is a pseudo-inverse encoder whose autoencoder reconstructs either view with squared error at most ε."
axis: architecture
source: "[[zhang2022how]]"
locator: "Assumption 3.1"
review: draft
---

For any non-degenerate decoder there is a pseudo-inverse encoder in the hypothesis class $\mathcal{F}$ whose composition with the decoder, the pseudo-autoencoder, satisfies

$$\mathbb{E}_x \left\lVert h(x) - x \right\rVert^2 \le \varepsilon ,$$

where $x$ is either a visible view $x_1$ or a masked view $x_2$, and $\varepsilon \ge 0$ bounds the autoencoding error. The assumption expresses that the encoder-decoder family can perform the ordinary autoencoding task.

```quote
For any non-degenerate decoder $g$, we assume the existence of a pseudo-inverse encoder $f_{g}\in{\mathcal{F}}$ such that the resulting pseudo autoencoder $h_{g}=g\circ f_{g}$ satisfies $\mathbb{E}_{x}\|h_{g}(x)-x\|^{2}\leq\varepsilon$, where $x$ represents either unmasked data $x_{1}$ or masked data $x_{2}$.
```

> [!notation]
> - $h$ — the pseudo-autoencoder; the source writes `h_g`.
> - $x_1$ — an unmasked (visible) view.
> - $x_2$ — a masked view.
> - $\varepsilon$ — the autoencoding error bound.

## Remarks

- This is a realizability condition on the encoder-decoder class, not a condition on training; it assumes the decoder can reconstruct either view from the pseudo-inverse encoder's representation.
- The source notes that the assumption is plausible for expressive deep networks but that autoencoding ability alone does not explain the success of masked autoencoders (Section 3.2 of [[zhang2022how]]).
