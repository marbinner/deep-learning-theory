---
type: result
summary: Up to a factor set by the gain and the standard deviation, the squared norm of the loss gradient in a layer's pre-normalization outputs is bounded by the squared norm of the unnormalized gradient with two non-negative terms removed.
rigor: proved
kind: theorem
provenance: published
source: "[[santurkar2018how]]"
locator: "Theorem 4.1"
assumes: ["[[Batch normalization (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Normalization layers]]", "[[Loss landscape]]"]
review: draft
---

Let a network contain a layer whose outputs over a mini-batch of size $B$ are $a_j \in \mathbb{R}^B$ for unit $j$, followed by [[Batch normalization (definition)|batch normalization]], and let $\hat{\mathcal{L}}$ be the loss of this network. Let $\mathcal{L}$ be the loss of the same network with the normalization removed, so that both networks have the same weights and the same loss function. Write

$$v_j = \nabla_{a_j}\mathcal{L}, \qquad \hat v_j = \nabla_{a_j}\hat{\mathcal{L}}$$

for the gradients of the two losses with respect to the pre-normalization outputs of unit $j$, and let $\bar v_j$ be the mean of the entries of $v_j$ over the mini-batch. Then

$$\lVert \hat v_j \rVert^2 \le \frac{\gamma_j^2}{\hat\sigma_j^2}\left(\lVert v_j \rVert^2 - B\,\bar v_j^2 - \frac{1}{B}\left\langle v_j, \hat a_j\right\rangle^2\right),$$

where $\gamma_j$ is the gain of the normalization and $\hat a_j$ its normalized outputs.

```quote
Theorem 4.1 (The effect of BatchNorm on the Lipschitzness of the loss) . For a BatchNorm network with loss $\widehat{\mathcal{L}}$ and an identical non-BN network with (identical) loss $\mathcal{L}$, [...] First, note that $\langle\bm{1},\partial L/\partial y\rangle^{2}$ grows quadratically in the dimension, so the middle term above is significant.
```

> [!notation]
> - $v_j$ — the gradient of the loss of the network without normalization with respect to the outputs of unit $j$ over the mini-batch.
> - $\bar v_j$ — the mean of that gradient over the mini-batch.
> - $\hat v_j$ — the gradient of the loss of the batch-normalized network with respect to the outputs of unit $j$ over the mini-batch.

## Proof

In the source, Appendix C.2. The gradient through the normalization has the closed form of Fact C.1: it is the gain over the standard deviation, times the gradient with respect to the normalized outputs with its mean over the mini-batch subtracted, minus its component along the normalized outputs. Squaring that expression and using that the normalized outputs have mean zero and squared norm $B$ gives the bound above, in which the two subtracted terms are non-negative. The source's `m` is the batch size, written $B$ here, and its `y` is the pre-normalization output, written $a$ here.

## Remarks

- The bound is on the activations, not on the parameters: it relates the gradient of the normalized network to the gradient of the unnormalized one with two non-negative terms removed, up to the factor $\gamma_j^2/\hat\sigma_j^2$. The source reads the bound as making the gradient a more reliable direction to step in, since the factor is small when the standard deviation of the layer's outputs is large. The source proves a corresponding minimax bound on the weights as its Theorem 4.4.
- The two subtracted terms are the squared mean of the gradient and its squared correlation with the normalized outputs. The source notes that the first grows with the size of the mini-batch, and that the second is expected to be bounded away from zero.
- The bound is not a statement about the whole network: the loss may contain further nonlinear layers after the normalized one, and the gain and shift are held fixed in the analysis.
