---
type: definition
kind: procedure
family: optimizer
aliases: [Kronecker-factored approximate curvature]
summary: A natural-gradient optimizer that partitions the Fisher information matrix into blocks for pairs of layers, each approximated by a Kronecker product, and preconditions the gradient by an approximate inverse.
axis: algorithm
source: "[[martens2015optimizing]]"
locator: "Abstract; Sections 3, 4, 6, 7 and 9"
order: second
momentum: heavy-ball
decoupled-weight-decay: no
state-per-parameter: 1
update-geometry: preconditioned
review: draft
---

**Kronecker-factored approximate curvature** (K-FAC) is an approximate [[Natural gradient descent|natural-gradient]] optimizer for a feedforward network. It partitions the [[Fisher information matrix]] $F$ into blocks, one for each pair of layers, and replaces each block by the Kronecker product of two smaller matrices: the second moment of the inputs of the two layers and the second moment of the back-propagated derivatives at the two layers. For layer $l$, let $a^{(l-1)}$ be its input vector with a final entry of 1, so that a single matrix carries the weights and the bias as in the source, and let $c^{(l)}$ be the derivative of the loss with respect to the pre-activation of layer $l$. The diagonal block and the two factors are

$$\tilde F_l = A_l \otimes G_l, \qquad A_l = \mathbb{E}\left[ a^{(l-1)} (a^{(l-1)})^\top \right], \qquad G_l = \mathbb{E}\left[ c^{(l)} (c^{(l)})^\top \right],$$

and an off-diagonal block uses the cross second moments of the corresponding inputs and derivatives. The matrix whose inverse the step uses is an approximation: either the block-diagonal matrix $\breve F$, which keeps the diagonal blocks of $\tilde F$ and whose inverse has the blocks $A_l^{-1} \otimes G_l^{-1}$, or a matrix $\hat F$ whose inverse is block-tridiagonal. With $\Delta_t$ the update proposal, the step is

$$\theta_{t+1} = \theta_t + \alpha_t \Delta_t, \qquad \Delta_t = -\breve F^{-1} \nabla_\theta \mathcal{L}(\theta_t),$$

where $\alpha_t$ is chosen at each iteration to minimize the local quadratic model computed with the exact Fisher, and $\hat F^{-1}$ replaces $\breve F^{-1}$ when the block-tridiagonal approximation is used.

The expectation of $A_l$ is over the training inputs, and that of $G_l$ over the training inputs and the model's predictive distribution. Because the inverse of a Kronecker product is the Kronecker product of the inverses, each block is inverted without forming the full Fisher; the source also gives a damping scheme that makes the step usable.

> [!notation]
> - $a^{(l)}$ — the vector of outputs of layer $l$ with a final entry of 1, of length $m_l + 1$; the source writes it `\bar{a}_{l}`.
> - $c^{(l)}$ — the derivative of the loss with respect to the pre-activation of layer $l$; the source writes it `g_l`.
> - $A_l$ — the second moment of the inputs of layer $l$.
> - $G_l$ — the second moment of the derivatives at layer $l$.
> - $\tilde F$ — the Kronecker-factored approximation to the Fisher, and $\tilde F_l$ its block for layer $l$.
> - $\breve F$ — the block-diagonal approximation to $\tilde F$ that keeps its diagonal blocks.
> - $\hat F$ — the approximation to $\tilde F$ whose inverse is block-tridiagonal.
> - $\Delta_t$ — the update proposal at step $t$: the negative gradient multiplied by the approximate inverse.
> - $\alpha_t$ — the scale of the update proposal at step $t$, chosen to minimize the local quadratic model.

```quote
We propose an efficient method for approximating natural gradient descent in neural networks which we call Kronecker-factored Approximate Curvature (K-FAC). K-FAC is based on an efficiently invertible approximation of a neural network’s Fisher information matrix which is neither diagonal nor low-rank, and in some cases is completely non-sparse. It is derived by approximating various large blocks of the Fisher (corresponding to entire layers) as being the Kronecker product of two much smaller matrices.
```

## Remarks

- The source writes the weight matrix of layer $i$, with the bias in its last column, as `W_i`, the input with the homogeneous coordinate as `\bar{a}_{i-1}`, the back-propagated derivative as `g_i`, the two second moments as `\bar{A}_{i-1,i-1}` and `G_{i,i}`, the block-diagonal and block-tridiagonal approximations of the inverse as `\breve{F}^{-1}` and `\hat{F}^{-1}`, and the step size as `\alpha`; this note writes $a^{(l-1)}$, $c^{(l)}$, $A_l$, $G_l$, $\tilde F$, $\breve F$, $\hat F$ and $\alpha_t$ in the wiki's notation, and uses the identity that the inverse of a Kronecker product is the Kronecker product of the inverses.
- The factorized block is an approximation: the expectation of a Kronecker product is not in general the Kronecker product of the expectations, and the source says it is unlikely to become exact under any realistic assumptions. Its error is bounded by cumulants of order three and higher of the layer activities and derivatives (Section 3.1, Equations (2)–(4)).
- The inverse is approximated as block-diagonal or block-tridiagonal. Approximating the inverse as block-diagonal is the same as approximating the Kronecker-factored Fisher itself as block-diagonal, whereas approximating the inverse as block-tridiagonal is not the same as a block-tridiagonal approximation of the Fisher (Sections 4.2 and 4.3). The source reports that the inverse exhibits the block-tridiagonal structure approximately while the Fisher itself does not, and that the block-tridiagonal approximation typically gave a 25% to 40% larger per-iteration progress than the block-diagonal one in its experiments (Section 13).
- Section 7 adds a momentum technique, which the entry's `momentum` records: the update is a combination of the current preconditioned proposal and the final update of the previous iteration, with coefficients chosen to minimize the quadratic model. The source reports that without this momentum technique K-FAC was not significantly faster than its SGD baseline on the deep autoencoders.
- Weight decay enters the objective as an $\ell_2$ penalty whose coefficient the source writes `\eta`, and the source adds that coefficient to the diagonal of the Fisher; the entry records that it is not decoupled from the gradient step.
- The source's experiments use an exponentially increasing mini-batch, from 1000 until it reaches the training-set size at iteration 500 (Section 13), and estimate the two second moments by exponentially decaying averages over past mini-batches (Section 5).