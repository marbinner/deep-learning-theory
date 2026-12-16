---
type: result
kind: theorem
summary: "Under the pseudo-inverse encoder assumption, the masked autoencoder reconstruction loss is at least a multiple of the alignment loss of pairs whose views share a complementary masked target."
rigor: proved
provenance: published
source: "[[zhang2022how]]"
locator: "Theorem 3.4"
assumes: ["[[Masked autoencoder]]", "[[Pseudo-inverse encoder with bounded autoencoding error]]"]
independent-of: [data, target, initialization, algorithm]
about: ["[[Masked prediction theory]]"]
review: draft
---

Let $h = D \circ E$ be a [[Masked autoencoder]] and suppose [[Pseudo-inverse encoder with bounded autoencoding error]] holds with error $\varepsilon$. For two visible views $x_1,x_1^+$, let $\mathcal{A}(x_1,x_1^+) = \mathbb{E}_{x_2}\mathcal{M}(x_1\mid x_2)\mathcal{M}(x_1^+\mid x_2)$ be the mask-induced edge weight on the visible view set, and let positive pairs $(x_1,x_1^+)$ be drawn from this augmentation graph. Define the symmetric alignment loss

$$\mathcal{L}_{\mathrm{align}}(h) = -\mathbb{E}_{x_1,x_1^+}\, h(x_1)^\top h(x_1^+) .$$

Then the masked autoencoder loss satisfies

$$\mathcal{L}_{\mathrm{MAE}}(h) \ge \frac{1}{2}\mathcal{L}_{\mathrm{align}}(h) - \varepsilon + \mathrm{const} = -\frac{1}{2}\,\mathbb{E}_{x_1,x_1^+}\, h(x_1)^\top h(x_1^+) - \varepsilon + \mathrm{const},$$

where the constant does not depend on $h$.

```quote
#### Theorem 3.4 .

Under Assumption 3.1, MAE’s reconstruction loss (Eq. (2)) can be lower bounded by the alignment loss between positive pairs $(x_{1},x^{+}_{1})\sim{\mathcal{A}}(x_{1},x_{1}^{+})$,

$${\mathcal{L}}_{\text{MAE}}(h)\geq\frac{1}{2}{\mathcal{L}}_{\text{align}}(h)-\varepsilon+\text{const}=-\frac{1}{2}\mathbb{E}_{x_{1},x_{1}^{+}}h(x_{1})^{\top}h(x_{1}^{+})-\varepsilon+\text{const}.$$

(7)
```

> [!notation]
> - $h$ — the masked autoencoder $D \circ E$.
> - $\mathcal{L}_{\mathrm{MAE}}$ — the masked autoencoder reconstruction loss.
> - $\mathcal{L}_{\mathrm{align}}$ — the symmetric alignment loss over mask-induced positive pairs.
> - $\mathcal{A}$ — the mask-induced edge weight on pairs of visible views: the probability that two views are the complements of a common masked view.
> - $x_1,x_1^+$ — two visible views that share a complementary masked view.
> - $x_2$ — a masked view.
> - $\mathcal{M}$ — the joint distribution of the two complementary views given the original input.
> - $\varepsilon$ — the autoencoding error bound of [[Pseudo-inverse encoder with bounded autoencoding error]].
> - $\mathrm{const}$ — a constant that does not depend on $h$.

## Proof

The source proves the result in Appendix A of [[zhang2022how]] by first bounding the MAE loss by an asymmetric alignment loss on the mask graph (Theorem 3.2) and then bounding that asymmetric loss by the symmetric alignment loss on the mask-induced augmentation graph (Theorem 3.3), using the arithmetic inequality that bounds the trace of a product by half the sum of squared norms.

## Remarks

- The theorem turns the reconstruction objective into an incremental alignment objective: a small masked reconstruction loss implies a small alignment loss on pairs of visible views that can arise as the complement of the same masked view. The pair affinity is induced entirely by the masking procedure, not by an external augmentation.
- The constant includes the contribution of the normalized pseudo-autoencoder outputs and is given explicitly in the proof of Theorem 3.3 of the source.
- The result requires no Lipschitz condition on the decoder; the translation to the encoder feature space is a separate corollary (Corollary 3.5 of [[zhang2022how]]).
