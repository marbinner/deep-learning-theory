---
type: definition
kind: object
family: normalization
summary: "A normalization layer that splits the channels of its summed inputs into groups, standardizes each group over its channels and spatial positions within one example, and rescales and shifts each channel with a learned gain and shift."
axis: architecture
source: "[[wu2018group]]"
locator: "Section 3.1, Eq. (7)"
normalizes-over: group
centres: true
learned-scale: true
learned-shift: true
batch-statistics: false
review: draft
---

**Group normalization** (GN) is a layer that splits the $m$ channels of its summed inputs into $G$ groups of $m/G$ channels and standardizes the activations of each group over that group's channels and the spatial positions of its feature map, within one example, and then rescales and shifts each channel with a gain and a shift learned with the rest of the network. Let $a \in \mathbb{R}^{m \times H \times W}$ be the summed inputs of the layer on one example, $a_{jqr}$ the value of channel $j$ at spatial position $(q, r)$, and $G$ the number of groups, a pre-defined hyper-parameter. The channel $j$ belongs to the group

$$g(j) = \left\lfloor \frac{jG}{m} \right\rfloor,$$

and for each group $g$ the layer computes the mean and the standard deviation of its activations,

$$\mu_g = \frac{1}{|\mathcal{S}_g|} \sum_{k \in \mathcal{S}_g} a_k, \qquad s_g = \sqrt{\frac{1}{|\mathcal{S}_g|} \sum_{k \in \mathcal{S}_g} \left(a_k - \mu_g\right)^2},$$

where $\mathcal{S}_g$ is the set of the activations of the channels of group $g$ at all spatial positions, which has $\frac{m}{G} H W$ of them, and $a_k$ is the value at the activation $k \in \mathcal{S}_g$. The layer then standardizes, and rescales and shifts,

$$z_{jqr} = \gamma_j \frac{a_{jqr} - \mu_{g(j)}}{\sqrt{s_{g(j)}^2 + \varepsilon}} + \beta_j,$$

where $z$ is what the rest of the network sees, and $\gamma_j$ and $\beta_j$ are the gain and the shift of channel $j$, learned with the rest of the network. The statistics do not depend on the batch: they are computed within each example, so GN does not exploit the batch dimension and its computation is independent of batch sizes (Section 1, Section 3.1).

```quote
Formally, a Group Norm layer computes $\mu$ and $\sigma$ in a set $\mathcal{S}_{i}$ defined as: [...] Given $\mathcal{S}_{i}$ in Eqn.(7), a GN layer is defined by Eqn.(1), (2), and (6). Specifically, the pixels in the same group are normalized together by the same $\mu$ and $\sigma$. GN also learns the per-channel $\gamma$ and $\beta$.
```

> [!notation]
> - $a$ — the summed input of the layer, before normalization; $a_{jqr}$ is the value of channel $j$ at spatial position $(q, r)$ of one example.
> - $q$, $r$ — the spatial coordinates of a position of the feature map, $1 \le q \le H$ and $1 \le r \le W$.
> - $G$ — the number of groups, a pre-defined hyper-parameter.
> - $g$ — the index of a group, from $1$ to $G$; $g(j)$ is the group that channel $j$ belongs to.
> - $\mathcal{S}_g$ — the set of the activations of the channels of group $g$ at all spatial positions of one example.
> - $\mu_g$ — the mean of the activations of group $g$, over $\mathcal{S}_g$.
> - $s_g$ — the standard deviation of the activations of group $g$, over $\mathcal{S}_g$.
> - $\varepsilon$ — a small constant added to the variance inside the square root of Eq. (2), as in the source.
> - $\gamma_j$ — the gain of channel $j$ in the normalization, learned.
> - $\beta_j$ — the shift of channel $j$ in the normalization, learned.
> - $z$ — the output of the normalized layer.

## Remarks

- With one group, $G = 1$, the statistics are computed over all channels and all spatial positions of one example, and the source states that GN becomes layer normalization: the two extreme cases of GN are equivalent to LN and IN (Section 3.1, "Relation to Prior Work"). With one channel per group, $G = m$, each channel is normalized over its own spatial positions, and the source states that GN becomes instance normalization.
- The number of groups is a hyper-parameter; the source sets $G = 32$ by default (Section 3.1, "Formulation"; Section 4.1, "Implementation details"), so a group holds $m/32$ channels. The source reports that the validation error is fairly flat in $G$: on ResNet-50 in ImageNet trained with a batch size of 32 per GPU, every $G$ from 64 down to 2 has an error within 0.6% of the best (0.6% at $G = 2$), while $G = 1$ (= LN) is 1.2% worse (Table 3, top panel).
- The statistics depend on the batch only through the examples themselves: they are computed within each example, and the source reports that the validation error is stable over batch sizes from 32 down to 2 per GPU, where batch normalization's error grows from 23.6% to 34.7% on ResNet-50 in ImageNet (Table 2, Section 4.1).
- In a convolutional network the source computes the statistics over the spatial axes $(H, W)$ of a 4D feature tensor with axes for the examples, the channels, the height and the width; for video features it extends the statistics over the temporal axis as well (Section 4.3). The note states the 2D case with one example, which is what the batch-independence of the layer makes the whole statement.
- The source writes the number of channels as `C` and the spatial axes as `H, W`; `H` is the Hessian in this wiki, so the note writes the number of channels $m$. It writes the standard deviation of a group as `\sigma`; the note writes $s_g$ because `\sigma` is the standard deviation of the label noise in this wiki. It writes the gain and the shift without an index; the note writes $\gamma_j$ and $\beta_j$ as in [[Batch normalization (definition)]].