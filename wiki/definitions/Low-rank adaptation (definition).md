---
type: definition
kind: procedure
axis: algorithm
summary: Fine-tuning that freezes a pretrained weight matrix and trains only a low-rank product added to it, so that the update has at most a chosen rank.
source: "[[hu2021lora]]"
locator: "Section 4.1, Equation (3)"
review: draft
---

Let $W_0 \in \mathbb{R}^{m \times d}$ be a pretrained weight matrix, with $m$ its output width and $d$ its input width. **Low-rank adaptation** (LoRA) freezes $W_0$ and represents its update by a product of two smaller matrices,

$$W = W_0 + \frac{\alpha}{r} U V ,$$

where $U \in \mathbb{R}^{m \times r}$, $V \in \mathbb{R}^{r \times d}$ and the rank $r$ is much smaller than $\min(m, d)$. Only $U$ and $V$ receive gradient updates. The adapted layer computes

$$h = W_0 x + \frac{\alpha}{r} U V x ,$$

so the update is zero at the start of training when $U$ is initialized at zero; the paper initializes $U$ (the paper's `B`) at zero and $V$ (the paper's `A`) from a Gaussian, and scales the update by $\alpha / r$ so that changing $r$ does not require retuning the learning rate. The adapted weight $W_0 + \frac{\alpha}{r} U V$ can be formed before deployment, which leaves inference unchanged.

```quote
For a pre-trained weight matrix $W_{0}\in\mathbb{R}^{d\times k}$, we constrain its update by representing the latter with a low-rank decomposition $W_{0}+\Delta W=W_{0}+BA$, where $B\in\mathbb{R}^{d\times r},A\in\mathbb{R}^{r\times k}$, and the rank $r\ll\min(d,k)$. During training, $W_{0}$ is frozen and does not receive gradient updates, while $A$ and $B$ contain trainable parameters. [...] We use a random Gaussian initialization for $A$ and zero for $B$, so $\Delta W=BA$ is zero at the beginning of training.
```

> [!notation]
> - $W_0$ — the pretrained weight matrix, which is frozen.
> - $U$, $V$ — the two trainable factors of the low-rank update: $U$ has shape $m \times r$ and $V$ has shape $r \times d$.
> - $r$ — the rank of the adapters.
> - $\alpha$ — the scale of the update, divided by the rank: the update is multiplied by $\alpha / r$.
> - $h$ — the output of the adapted layer.

## Remarks

- The paper writes the weight matrix as $W_{0} \in \mathbb{R}^{d \times k}$ and the adapted layer as `h = W_{0}x + \Delta W x`; this note writes the input width as $d$ and the output width as $m$, so the two dimensions are $m$ and $d$.
- The paper writes the two factors as `A` and `B`; this note writes them as $U$ and $V$ because $B$ is the batch size in the wiki's notation.
- The definition fixes the parameterization, not how the factors are optimized. The paper trains them with Adam (Section 4.1), and later work analyzes the learning rates of the two factors separately ([[hayou2024lora]]).
- The paper applies the construction to the query, key, value and output projections of the Transformer and freezes the MLP modules in its experiments (Section 4.2). The definition itself applies to any dense layer.
- Setting $r$ to the rank of $W_0$ makes the update as expressive as a full weight update; the paper states this informally and does not prove it (Section 4.1).
