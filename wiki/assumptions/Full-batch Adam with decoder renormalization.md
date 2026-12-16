---
type: assumption
axis: algorithm
summary: The sparse autoencoder is trained by full-batch Adam at learning rate 10^-3 for 200,000 updates on 2^18 samples, renormalizing decoder columns after each step.
source: "[[plascencia2026diffuse]]"
locator: "Section 3, Model and training"
review: draft
---

The centered sparse autoencoder has encoder $c(a) = \varphi(W_{\mathrm{enc}} a + b_{\mathrm{enc}})$ and decoder matrix $\Psi$ with unit-norm columns and no output bias. It is trained on the objective

$$G_\lambda(\Psi, W_{\mathrm{enc}}, b_{\mathrm{enc}}) = \mathbb{E}\Big[\tfrac{1}{2}\lVert a - \Psi c(a) \rVert_2^2 + \lambda \lVert c(a) \rVert_1\Big]$$

by full-batch Adam with learning rate $\eta = 10^{-3}$, Adam decay rates 0.9 and 0.999, and denominator constant $\varepsilon = 10^{-8}$, for $2\times 10^5$ updates, each using the exact gradient of the full $2^{18}$-sample mean. Decoder columns are renormalized after every step, and twenty independent initializations are trained per cell.

```quote
The centered SAE has encoder $c(y)=\mathrm{ReLU}(Wy+b)$ and decoder $\Psi\in\mathbb{R}^{n\times M}$ with unit-norm columns and no output bias, trained on [...] by full-batch Adam [19] (learning rate $10^{-3}$, $\beta=(0.9,0.999)$, $\epsilon=10^{-8}$) for $2\times 10^{5}$ updates, each update taking the exact gradient of the full $2^{18}$-sample mean. Decoder columns are renormalized after every step. Twenty independent initializations are trained per cell.
```

> [!notation]
> - $\Psi$ — the decoder matrix, with unit-norm columns in $\mathbb{R}^d$.
> - $M$ — the number of atoms, that is, the dictionary size.
> - $W_{\mathrm{enc}}$ — the encoder matrix.
> - $b_{\mathrm{enc}}$ — the encoder bias vector.
> - $c(a)$ — the vector of latent activations for activation $a$.
> - $a$ — the input activation vector.
> - $G_\lambda$ — the training objective over the encoder, decoder and bias.
> - $\varepsilon$ — the denominator constant of Adam, $10^{-8}$.

## Remarks

The source writes the activation as `y`, the encoder bias as `b`, the encoder and decoder matrices as `W` and `\Psi`, and Adam's denominator constant as `\epsilon`; this page writes $a$, $b_{\mathrm{enc}}$, $W_{\mathrm{enc}}$, $\Psi$ and $\varepsilon$. The source also trains a companion grid with minibatch Adam on random batches of 4,096 samples for the same number of steps; that is a different algorithm condition, reported in the remarks of the results that mention the companion grid.
