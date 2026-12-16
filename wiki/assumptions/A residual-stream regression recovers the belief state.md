---
type: assumption
axis: algorithm
summary: "The representation is found by an affine regression from the residual-stream activations to the ground-truth belief states, fitted by least squares over all input sequences and positions."
source: "[[shai2024belief]]"
locator: "Section 2.3 and Appendix A.5"
review: draft
---

The representation of the belief state in the residual stream is found by an **affine regression**: from the residual-stream activations $a \in \mathbb{R}^{d_{\mathrm{resid}}}$ of every input sequence at every context position — a single layer, or the concatenation of layers — to the ground-truth belief states $\beta \in \mathbb{R}^{|\mathcal{S}|}$ of those sequences, the regression fits the affine map $\beta \approx M a + c$ that minimises the mean squared error,

$$\min_{M, c} \sum_i \lVert \beta_i - (M a_i + c) \rVert^2,$$

the sum over all input sequences in the dataset, where $M \in \mathbb{R}^{|\mathcal{S}| \times d_{\mathrm{resid}}}$ and $c \in \mathbb{R}^{|\mathcal{S}|}$. The matrix $M$ projects from the residual stream to the probability simplex of the ground-truth process as closely as a linear map can; the quality of the representation is read off the mean squared error of the fit and of the geometry it produces. The source writes the label `b` and the weight `W`, which the wiki reserves for the bias vector and the weight matrix of a layer; here they are $\beta$ and $M$.

```quote
We then use standard linear regression to find an affine map from $a$ to $b$, of the form $b\approx Wa+c$, where $W\in\mathbb{R}^{|\mathcal{S}|\times d_{\text{resid}}}$ is a weight matrix and $c\in\mathbb{R}^{|\mathcal{S}|}$ is a bias vector. Parameters $W$ and $c$ are found by minimizing the mean squared error between the predicted belief states and the true belief states.
```

> [!notation]
> - $a$ — the residual-stream activation of one input sequence at one context position, in $\mathbb{R}^{d_{\mathrm{resid}}}$: a single layer, or the concatenation of all layers.
> - $d_{\mathrm{resid}}$ — the dimension of the residual stream, or of the concatenation of the layers' residual streams.
> - $\mathcal{S}$ — the set of hidden states of the data-generating process, finite; $|\mathcal{S}|$ their number.
> - $\beta$ — the ground-truth belief state of the input sequence: the probability distribution over the hidden states of the data-generating process that the sequence induces, in $\mathbb{R}^{|\mathcal{S}|}$.
> - $M$ — the weight matrix of the regression, in $\mathbb{R}^{|\mathcal{S}| \times d_{\mathrm{resid}}}$.
> - $c$ — the bias vector of the regression, in $\mathbb{R}^{|\mathcal{S}|}$.

## Remarks

- The procedure is a probe with a known target: the labels $\beta$ are computed from the ground-truth process, not learned, and the regression is linear and affine, so no nonlinear decoder is fitted.
- The source reports controls on this procedure: cross-validation over input-activation pairs, and a shuffle of the input-point correspondences that preserves the fractal shape of the simplex but destroys its association with the inputs ([[shai2024belief]], Section 3.1, Figure 6).
- The regression answers whether a linear map of the residual stream reproduces the belief geometry; it does not by itself show that the model computes the belief update ([[shai2024belief]], Section 4.4).