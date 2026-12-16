---
type: result
kind: theorem
summary: "For U-MAE with a bi-Lipschitz decoder and coefficient one over four times the Lipschitz constant, the downstream classification error of the mean classifier is bounded by the U-MAE loss plus the mask-induced label error."
rigor: proved
provenance: published
source: "[[zhang2022how]]"
locator: "Theorem 4.1"
assumes: ["[[Masked autoencoder]]", "[[Uniformity-enhanced masked autoencoder loss]]", "[[Pseudo-inverse encoder with bounded autoencoding error]]", "[[Decoder is bi-Lipschitz]]", "[[Uniformity coefficient equals one over four times the Lipschitz constant]]"]
independent-of: [data, target, initialization, algorithm]
quantity: []
about: ["[[Masked prediction theory]]"]
review: draft
---

Let $h = D \circ E$ be a [[Masked autoencoder]] with decoder $D$ satisfying [[Decoder is bi-Lipschitz]] with constant $\kappa_L$, and let $h$ be trained with the [[Uniformity-enhanced masked autoencoder loss]] whose coefficient is set as in [[Uniformity coefficient equals one over four times the Lipschitz constant]]. Suppose [[Pseudo-inverse encoder with bounded autoencoding error]] holds with error $\varepsilon$. For a $c$-class linear classification task with mean classifier $g_f$ built from the class-mean representations of the encoder $E$, define the mask-induced label error

$$\zeta = \mathbb{E}_{\bar{x},x_1}\,\mathbf{1}\!\left[y(x_1)\neq y(\bar{x})\right],$$

where $y(\bar{x})$ is the label of the original input and $y(x_1)$ the class of its visible view. Then the downstream classification error of the encoder is bounded by

$$\mathbb{P}\!\left(y(\bar{x})\neq g_f(\bar{x})\right) \le c_1\kappa_L\,\mathcal{L}_{\mathrm{U\text{-}MAE}}(h) + c_2\zeta + c_3\kappa_L\varepsilon + c_4,$$

where $c_1,\dots,c_4$ are constants and $c_3>1$. The source writes the Lipschitz constant as $L$.

```quote
#### Theorem 4.1 .

Denote the mask-induced label error as $\alpha=\mathbb{E}_{\bar{x},x_{1}}\mathbbm{1}[{y(x_{1})\neq y(\bar{x})}]$. Then, for $\forall\ h\in{\mathcal{H}}$ (the hypothesis class) with $h=g\circ f$, the downstream classification error of its encoder can be upper bounded by its U-MAE pretraining loss:

$\displaystyle\operatorname{Pr}(\bar{y}\neq p_{f}(\bar{x}))\leq c_{1}L\cdot{\mathcal{L}}_{\text{U-MAE}}(h)+c_{2}\alpha+c_{3}L\varepsilon+c_{4},$

(14)

where $c_{1},\dots,c_{4}$ are constants and $c_{3}>1$.
```

> [!notation]
> - $h$ — the masked autoencoder $D \circ E$.
> - $\mathcal{L}_{\mathrm{U\text{-}MAE}}$ — the uniformity-enhanced masked autoencoder loss.
> - $\bar{x}$ — an original input.
> - $x_1$ — a visible view of $\bar{x}$.
> - $\zeta$ — the mask-induced label error: the probability that the visible view's class differs from the original class; the source writes `\alpha`.
> - $g_f$ — the mean classifier built from the class-mean encoder representations; the source writes `p_f`.
> - $\kappa_L$ — the bi-Lipschitz constant of the decoder; the source writes `L`.
> - $\varepsilon$ — the autoencoding error bound.
> - $c_1,\dots,c_4$ — constants independent of $h$ and the data.

## Proof

The source proves the theorem in Appendix A.5 of [[zhang2022how]]. The proof combines the lower bound of the U-MAE loss by the spectral contrastive loss (Theorem 3.7) with the spectral contrastive downstream bound on the mask-induced augmentation graph, splitting the error into the pretraining loss term, the label error $\zeta$, the autoencoding error $\varepsilon$ and constants.

## Remarks

- The bound makes explicit the trade-off in the mask ratio: a larger mask ratio tends to increase the label error $\zeta$ but improves the connectivity of the mask-induced augmentation graph; the source analyzes this in Section 4.2 and estimates the same two quantities on CIFAR-10.
- The result is an upper bound for the mean classifier at the population level, not a guarantee that a trained network reaches the objective's minimizer; the autoencoding error $\varepsilon$ and the Lipschitz constant $\kappa_L$ of a real decoder are not estimated by the theory.
- The source's Theorem 4.2 gives a common lower bound on the U-MAE loss in terms of the residual eigenvalues of the augmentation graph; the two theorems are combined in Section 4.1 to discuss the mask-ratio trade-off.
