---
type: definition
kind: object
family: normalization
summary: Batch normalization with a per-dimension affine correction of the standardized activation, computed from the mini-batch, towards estimates of the population mean and standard deviation, held constant in the gradient.
axis: architecture
source: "[[ioffe2017batch]]"
locator: "Section 3, Algorithm 1"
variant-of: "[[Batch normalization]]"
normalizes-over: batch
centres: yes
learned-scale: yes
learned-shift: yes
batch-statistics: yes
review: draft
---

**Batch renormalization** is a layer that standardizes each of its summed inputs by the mean and variance of that unit over the mini-batch, then applies a per-dimension affine correction towards moving estimates of the population mean and standard deviation, held constant in the gradient, and rescales and shifts the result with a learned gain and a learned shift. It changes [[Batch normalization]], which standardizes by the batch statistics alone and uses its estimates of the population statistics only at inference, so that the activations of a layer during training differ from those at inference when the mini-batches are small or are not sampled independently. Let $a_i \in \mathbb{R}^m$ be the summed inputs of the layer on example $i$ of a mini-batch of size $B > 1$, and $a_{ij}$ the value of unit $j$ on that example; the layer computes the mean $\bar a_j$ and the variance of unit $j$ over the mini-batch as in [[Batch normalization]] and standardizes,

$$\hat a_{ij} = \frac{a_{ij}-\bar a_j}{\sqrt{\hat s_j^2+\varepsilon}},$$

then applies the correction,

$$r_j = \operatorname{clip}\left(\frac{\hat s_j}{s_j},\, 1/r_{\max},\, r_{\max}\right), \qquad v_j = \operatorname{clip}\left(\frac{\bar a_j-\mu_j}{s_j},\, -v_{\max},\, v_{\max}\right),$$

$$z_{ij} = \gamma_j\left(\hat a_{ij}\, r_j + v_j\right) + \beta_j,$$

where $z$ is what the rest of the network sees, $\mu_j$ and $s_j$ are the moving estimates of the mean and standard deviation of unit $j$ over the training data, updated during training with the batch statistics at rate $\alpha$, and the values of $r_j$ and $v_j$ are treated as constants in the gradient computation: their gradients are not backpropagated, though the statistics they are computed from are. At inference the correction drops out and the layer standardizes with the estimates, $z_{ij} = \gamma_j (a_{ij}-\mu_j)/s_j + \beta_j$. With $\mu_j$ and $s_j$ the expectations of $\bar a_j$ and $\hat s_j$ over the mini-batches, the correction is the identity in expectation, and batch normalization is the special case $r_j = 1$, $v_j = 0$. In practice the bounds start tight, $r_{\max} = 1$ and $v_{\max} = 0$, which is batch normalization, and are relaxed during training.

```quote
We propose to retain $r$ and $d$, but treat them as constants for the purposes of gradient computation. [...] We refer to batch normalization augmented with this affine transform as Batch Renormalization: the fixed (for the given minibatch) $r$ and $d$ correct for the fact that the minibatch statistics differ from the population ones. [...] In practice, it is beneficial to train the model for a certain number of iterations with batchnorm alone, without the correction, then ramp up the amount of allowed correction. We do this by imposing bounds on $r$ and $d$, which initially constrain them to $1$ and $0$, respectively, and then are gradually relaxed.
```

> [!notation]
> - $\mu_j$ — the moving estimate of the mean of unit $j$ over the training data, updated during training.
> - $s_j$ — the moving estimate of the standard deviation of unit $j$ over the training data, updated during training.
> - $\alpha$ — the rate at which the moving estimates are updated with the batch statistics.
> - $r_j$ — the scale of the correction of unit $j$ towards the moving estimates, held constant in the gradient; the source's `r`.
> - $v_j$ — the shift of the correction of unit $j$ towards the moving estimates, held constant in the gradient; the source's `d`, which the note writes $v$ because $d$ is the input dimension in this wiki.
> - $r_{\max}$, $v_{\max}$ — the bounds on the correction: the scale is kept in $[1/r_{\max}, r_{\max}]$ and the shift in $[-v_{\max}, v_{\max}]$.
> - $\operatorname{clip}$ — the clipping operator: it leaves its first argument unchanged when it lies between the two bounds that follow it and moves it to the nearer bound otherwise.

## Remarks

- The source writes the summed input as `x` and the standardization of it as $\widehat{x}$; this note writes them $a$ and $\hat a$ as in [[Batch normalization]], and writes the batch standard deviation $\sigma_{\mathcal{B}}$ as $\hat s_j$ and the moving estimates $\mu$, $\sigma$ as $\mu_j$, $s_j$ because $\sigma$ is the standard deviation of the label noise in this wiki. It writes the mini-batch size `m`, which this note writes $B$, and the correction's scale and shift `r` and `d` with the bounds $r_{\text{max}}$, $d_{\text{max}}$, which this note writes $r_j$, $v_j$ and $r_{\max}$, $v_{\max}$.
- The moving averages $\mu$ and $\sigma$ are computed during training but used only at inference in batch normalization; batch renormalization uses them during training to perform the correction, and the source uses a fairly high update rate $\alpha$ so that they do not become stale relative to the model parameters (Section 3). The experiments use $\alpha = 0.01$, with $r_{\max} = 1$ and $v_{\max} = 0$ for the first 5000 steps and then $r_{\max} = 3$ at 40k steps and $v_{\max} = 5$ at 25k steps (Section 4); the final values clip a small fraction of the $r$ and none of the $v$.
- The gradient of the loss with respect to the summed input, read through the correction, first scales by $r/\hat s$ and then projects onto the null space of the vectors of all ones and of the summed inputs across the mini-batch; for $r = \hat s/s$ this is the backpropagation of the transformation $(a-\mu)/s$ with that projection added (Section 3). The source reports that batch renormalization shares the beneficial properties of batch normalization, such as insensitivity to initialization and efficient training with large learning rates, and ensures that all layers are trained on the internal representations the inference model will use.
- In a convolutional layer the statistics are computed jointly over the examples of the mini-batch and all its spatial locations, and one gain and one shift are learned per feature map; the source fixes $\gamma = 1$ in its experiments, since it can be propagated through the ReLU and absorbed into the next layer, and both batch normalization and batch renormalization normalize each feature map over the examples and the spatial locations (Section 4).
- The source states no theorem: the improvement is measured on Inception-v3 on ImageNet, trained on 50 synchronized workers each with a minibatch of 32 (Section 4) — with the normalization over microbatches of 4 examples in the small-minibatch experiment (74.2% vs 76.5%) and over minibatches of 2 images for each of 16 random labels in the non-i.i.d. one (67% vs 78.5%); at minibatches of 32 normalized over 32 it matches batch normalization rather than improving on it (78.3% vs 78.5%).