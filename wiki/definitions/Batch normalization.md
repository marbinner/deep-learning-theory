---
type: definition
kind: object
family: normalization
summary: A layer that standardizes each of its summed inputs by the mean and variance of that unit over the mini-batch, then rescales and shifts it with a learned gain and shift.
aliases: [BatchNorm]
axis: architecture
source: "[[ioffe2015batch]]"
locator: "Section 3, Algorithm 1"
normalizes-over: batch
centres: yes
learned-scale: yes
learned-shift: yes
batch-statistics: yes
review: draft
---

**Batch normalization** is a layer that standardizes each of its summed inputs by the mean and variance of that unit over the mini-batch, then rescales and shifts it with a learned gain and a learned shift, so that the layer can represent the identity map. Let $a_i \in \mathbb{R}^m$ be the summed inputs of the layer on example $i$ of a mini-batch of size $B > 1$, and $a_{ij}$ the value of unit $j$ on that example. Batch normalization computes the mean $\bar a_j$ and the variance of unit $j$ over the mini-batch,

$$\bar a_j = \frac{1}{B}\sum_{i=1}^{B} a_{ij}, \qquad \hat s_j^2 = \frac{1}{B}\sum_{i=1}^{B}\left(a_{ij}-\bar a_j\right)^2,$$

standardizes, and rescales and shifts,

$$\hat a_{ij} = \frac{a_{ij}-\bar a_j}{\sqrt{\hat s_j^2+\varepsilon}}, \qquad z_{ij} = \gamma_j\,\hat a_{ij} + \beta_j,$$

where $z$ is what the rest of the network sees. Each unit is normalized on its own: the source notes that the use of mini-batches is enabled by computing the variance of each dimension alone rather than a joint covariance, since with a joint covariance the mini-batch size is likely to be smaller than the number of activations being whitened, and the covariance matrices singular. The gain $\gamma_j$ and the shift $\beta_j$ are learned with the other parameters of the network; since each mini-batch produces estimates of the statistics $\bar a_j$ and $\hat s_j^2$, those statistics take part in the gradient backpropagation, and a batch-normalized model can be trained by batch gradient descent, or by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on a mini-batch of size greater than one, or by any of its variants; at inference it instead uses estimates of the mean and variance of the whole training set, and since these are fixed during inference, its output is a single linear transform applied to each activation.

```quote
[...] we will normalize each dimension [...] where the expectation and variance are computed over the training data set. [...] To accomplish this, we introduce, for each activation $x^{(k)}$, a pair of parameters $\gamma^{(k)},\beta^{(k)}$, which scale and shift the normalized value: [...] These parameters are learned along with the original model parameters, and restore the representation power of the network. [...] Therefore, we make the second simplification: since we use mini-batches in stochastic gradient training, each mini-batch produces estimates of the mean and variance of each activation.
```

> [!notation]
> - $a$ — the summed input of a layer, before normalization; $a_{ij}$ is the value of unit $j$ on example $i$ of the mini-batch.
> - $\bar a_j$ — the mean of unit $j$ over the mini-batch.
> - $\hat s_j^2$ — the variance of unit $j$ over the mini-batch, and $\hat s_j$ its standard deviation.
> - $\hat a$ — the standardized summed input of a layer.
> - $\varepsilon$ — a constant added to the mini-batch variance for numerical stability.
> - $\gamma_j$ — the gain of unit $j$ in the normalization, learned.
> - $\beta_j$ — the shift of unit $j$ in the normalization, learned.
> - $z$ — the output of the batch-normalized layer.

## Remarks

- The source writes `m` for the size of the mini-batch; this wiki writes $B$ for the batch size and keeps $m$ for the width of a layer. The source writes the summed input as `\mathrm{x}` and the output of the layer as `y`, which is the label in this wiki, so the note writes them $a$ and $z$. The source writes the mini-batch standard deviation as `\sigma_{\mathcal{B}}`; the note writes $\hat s_j$ because $\sigma$ is the standard deviation of the label noise in this wiki.
- In a convolutional layer the statistics are computed jointly over the whole feature map, across the examples of the mini-batch and all its spatial locations, and one gain and one shift are learned per feature map rather than per activation (Section 3.2). The definition above states the per-activation form.
- The layer changes optimization as well as scale: with batch normalization, backpropagation through a layer is unaffected by the scale of its parameters — scaling a unit's weight vector by a positive constant leaves the layer's output and its Jacobian unchanged ([[ioffe2015batch]], Section 3.3) — and [[santurkar2018how]] find that batch normalization makes the loss less Lipschitz and its gradients more Lipschitz ([[Batch normalization reduces the loss gradient in a layer's activations]]).
- The definition says nothing about why the layer helps. The source's stated reason is the reduction of internal covariate shift. [[santurkar2018how]] measure internal covariate shift as they define it — the difference between a layer's gradient before and after updates to the preceding layers (Definition 2.1) — and report that the networks with batch normalization show a shift that is similar, or even worse, and often an increase, and that batch normalization might not even reduce it; for the stability of the layer-input distributions they report only that the difference between the two networks seems to be marginal ([[Batch normalization does not reduce internal covariate shift]]).
