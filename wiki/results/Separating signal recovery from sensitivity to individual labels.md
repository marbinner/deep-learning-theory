---
type: result
summary: "On a noisy signed product, a pair of independent label draws separates variation along the true signal from variation orthogonal to it, and measures alignment with the particular labels."
kind: theorem
rigor: proved
assumes: ["[[Independent draws of the noisy labels on one training design]]", "[[Squared loss]]"]
independent-of: [architecture, initialization, algorithm]
quantity: ["[[Fraction of predictable squared loss recovered]]"]
models: ["[[Sparse parity]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Use [[Independent draws of the noisy labels on one training design]] and measure [[Fraction of predictable squared loss recovered|recovery]] $G$ under [[Squared loss|squared loss]]. Let $u$ denote the signed product of three latent coordinates, so the regression function is $\beta u$. Use the population input inner product and its norm. For a predictor $g$, put $z=g/\beta$, $\alpha=\langle z,u\rangle$ and $Qz=z-\alpha u$. Then

$$1-G(g)=(1-\alpha)^2+\lVert Qz\rVert^2.$$

Let $g_1,g_2$ be the two trained functions, with normalized versions $z_1,z_2$. All expectations below are over the label draws conditional on the shared inputs, task and other randomness. For either the projection onto $u$, the orthogonal projection $Q$ or the identity, denoted by $T$,

$$\mathbb E\frac{\lVert T(z_1-z_2)\rVert^2}{2}
=\mathbb E\lVert T(z_1-\mathbb E z_1)\rVert^2.$$

The sample alignment with individual label fluctuations satisfies

$$\mathbb E\frac{\sum_i(g_1(x_i)-g_2(x_i))(y_i^{(1)}-y_i^{(2)})}{2(1-\beta^2)}
=\frac{\sum_i\operatorname{Cov}(g_1(x_i),y_i^{(1)})}{1-\beta^2}.$$

For an affine rule with vector of training predictions $M y^{(1)}+c$, where $M,c$ are fixed before the label draw, this last expression is $\operatorname{tr} M$.

> [!notation]
> - $u$, $z$, $\alpha$, $Q$, $T$ — unit signal, normalized predictor, signal coefficient, projection orthogonal to the signal and one of the three projections.
> - $M$, $c$ — matrix of a linear response to training labels and fixed intercept.

## Proof

Since $u^2=1$ pointwise, its population norm is one. The unrecovered fraction is $\lVert z-u\rVert^2$. The first formula is its orthogonal decomposition.

Subtract the common conditional mean from both $z_1$ and $z_2$. Their centered projections are independent with mean zero. Expanding the squared difference cancels the cross term in expectation and leaves twice the same variance.

The alignment follows by expanding each product of differences. Within a run there are two identical expectations of a prediction times a label. Between runs there are two products of marginal means. Finally the labels have conditional covariance matrix $(1-\beta^2)I_n$, so the sum of prediction-label covariances in the affine case is $(1-\beta^2)\operatorname{tr} M$. ∎

## Remarks

Orthogonal energy includes systematic errors as well as noise sensitivity. Variation between two label draws can reflect different features learned during training. The experiment [[Predicting when widening helps on a noisy rotated triple]] also changes the labels after a common initial segment of training to test the effect of continuing with noisy labels.
