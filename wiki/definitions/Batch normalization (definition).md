---
type: definition
kind: procedure
summary: A layer that standardizes each activation over the mini-batch and then rescales and shifts it with a learned gain and a learned shift.
axis: architecture
source: "[[ioffe2015batch]]"
locator: "Section 3, Algorithm 1"
review: draft
---

**Batch normalization** is a layer inserted into a network that standardizes each of its inputs over the mini-batch, then rescales and shifts the result with a gain and a shift learned with the rest of the network.

Let $a_i \in \mathbb{R}^m$ be the summed inputs of the layer on example $i$ of a mini-batch of size $B>1$, and $a_{ij}$ the value of unit $j$ on that example. Over the mini-batch, batch normalization computes

$$\bar a_j = \frac{1}{B}\sum_{i=1}^{B} a_{ij}, \qquad \hat\sigma_j^2 = \frac{1}{B}\sum_{i=1}^{B}\left(a_{ij}-\bar a_j\right)^2,$$

$$\hat a_{ij} = \frac{a_{ij}-\bar a_j}{\sqrt{\hat\sigma_j^2+\varepsilon}}, \qquad z_{ij} = \gamma_j\,\hat a_{ij} + \beta_j .$$

The output $z$ of the layer is what the rest of the network sees. The gain $\gamma_j$ and the shift $\beta_j$ are learned by gradient descent along with the other parameters, and they let the layer represent the identity map.

```quote
For a layer with $d$-dimensional input $\mathrm{x}=(x^{(1)}\ldots x^{(d)})$, we will normalize each dimension [...] where the expectation and variance are computed over the training data set. [...] To accomplish this, we introduce, for each activation $x^{(k)}$, a pair of parameters $\gamma^{(k)},\beta^{(k)}$, which scale and shift the normalized value: [...] These parameters are learned along with the original model parameters, and restore the representation power of the network. [...] In the batch setting where each training step is based on the entire training set, we would use the whole set to normalize activations. However, this is impractical when using stochastic optimization. Therefore, we make the second simplification: since we use mini-batches in stochastic gradient training, each mini-batch produces estimates of the mean and variance of each activation.
```

> [!notation]
> - $a$ — the summed input of a layer, before normalization.
> - $\bar a_j$ — the mean of unit $j$ over the mini-batch.
> - $\hat\sigma_j$ — the standard deviation of unit $j$ over the mini-batch.
> - $\varepsilon$ — a constant added to the variance for numerical stability.
> - $\gamma_j$ — the gain of unit $j$ in the normalization, learned.
> - $\beta_j$ — the shift of unit $j$ in the normalization, learned.
> - $z$ — the output of the batch-normalized layer.

## Remarks

- At inference the layer uses the population statistics of the whole training set, with the variance taken as the unbiased estimate over the training mini-batches, so that its output for an example no longer depends on the other examples it is evaluated with. Moving averages of the mini-batch statistics are mentioned in the source as a way to track the accuracy of a model as it trains.
- The source writes `m` for the size of the mini-batch; this wiki writes $B$ for the batch size and keeps $m$ for the width of a layer. The source writes the output of the layer as `y`, which is the label in this wiki, so the note writes it $z$.
- A normalization that standardizes by the statistics of the whole training set, rather than of the mini-batch, does not take part in the gradient in the same way; the source's Section 2 gives the example of a bias that grows without changing the loss when the normalization is computed outside the gradient step.
- The definition says nothing about why the layer helps. The source's stated reason is the reduction of internal covariate shift, which [[santurkar2018how]] measures and does not find.
