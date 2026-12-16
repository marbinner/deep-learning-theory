---
type: assumption
summary: "The decoder is bi-Lipschitz with a constant that bounds how much it stretches or shrinks squared distances between its inputs."
axis: architecture
source: "[[zhang2022how]]"
locator: "Corollary 3.5"
review: draft
---

The decoder $D$ is **bi-Lipschitz** with constant $\kappa_L \ge 1$: for all inputs $a,c$,

$$\frac{1}{\kappa_L}\lVert a - c \rVert^2 \le \lVert D(a) - D(c) \rVert^2 \le \kappa_L \lVert a - c \rVert^2 .$$

The source writes the constant as $L$; this note writes $\kappa_L$ to keep $L$ for depth.

```quote
Under Assumption 3.1 and the assumption that the decoder is $L$-bi-Lipschitz, i.e., $\forall\ (x_{1},x_{2}),1/L\|x_{1}-x_{2}\|^{2}\leq\|g(x_{1})-g(x_{2})\|^{2}\leq L\|x_{1}-x_{2}\|^{2}.$
Then, the MAE reconstruction loss can be lower bounded by the alignment loss w.r.t. the encoder outputs:

$${\mathcal{L}}_{\text{MAE}}(h)\geq-1/(2L)\cdot\mathbb{E}_{x_{1},x_{1}^{+}}f(x_{1})^{\top}f(x_{1}^{+})-\varepsilon+const.$$
```

> [!notation]
> - $D$ — the decoder; the source writes `g`.
> - $a$ — one input to the decoder; the source writes `x_1`.
> - $c$ — a second input to the decoder; the source writes `x_2`.
> - $\kappa_L$ — the bi-Lipschitz constant of the decoder; the source writes `L`.
> - $\varepsilon$ — the autoencoding error bound.

## Remarks

- The definition is equivalent to $D$ being injective with an inverse that is also Lipschitz on the image; the two-sided bound controls distances in both directions.
- The source uses this condition to translate an alignment loss in the decoder's output space to an alignment loss in the encoder's feature space (Corollary 3.5 of [[zhang2022how]]).
