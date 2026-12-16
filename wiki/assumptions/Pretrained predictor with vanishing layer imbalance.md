---
type: assumption
aliases: [Vanishing layer imbalance around a pretrained predictor]
summary: Fine-tuning starts from a fixed nonzero pretrained predictor, with the squared difference of the two layer weights vanishing.
axis: initialization
source: "[[decleves2026statistical]]"
locator: "Section 3.1, unnumbered initialization display after Eq. (2)"
models: ["[[Diagonal linear network]]"]
review: draft
---

The [[Diagonal linear network (definition)|diagonal linear network]] is parameterized by a hidden weight vector $u^\mu \in \mathbb{R}^d$ and a readout weight vector $v^\mu \in \mathbb{R}^d$, with predictor

$$\beta^\mu = u^\mu \odot v^\mu ,$$

where $\odot$ is the entrywise product. A pretrained predictor $\beta^0 \in \mathbb{R}^d$ is fixed independently of the downstream design and noise. For an imbalance parameter $\mu > 0$, the weights are initialized so that $u^\mu(0) \odot v^\mu(0) = \beta^0$ and $(u^\mu_j(0))^2 - (v^\mu_j(0))^2 = 2\mu$ for every coordinate $j \in [d]$. Equivalently, $(u^\mu_j(0))^2 = \sqrt{(\beta^0_j)^2 + \mu^2} + \mu$ and $(v^\mu_j(0))^2 = \sqrt{(\beta^0_j)^2 + \mu^2} - \mu$, with signs chosen so that $u^\mu_j(0) v^\mu_j(0) = \beta^0_j$. The statements about this initialization concern the limit $\mu \to 0$ with $\beta^0$ fixed, in which the layer imbalance vanishes while the pretrained predictor does not.

> [!notation]
> - $u$ — the hidden weight vector of the two-layer diagonal network; $u^\mu$ is its value at imbalance $\mu$.
> - $v$ — the readout weight vector; $v^\mu$ is its value at imbalance $\mu$.
> - $\beta$ — the linear predictor coefficient vector; $\beta^\mu$ is the predictor during fine-tuning, $\beta^0$ is the fixed pretrained predictor, and $\beta^\mu_\infty$ is the limit of the predictor at imbalance $\mu$.
> - $\mu$ — the layer imbalance parameter, sent to zero.

```quote
We parameterize the predictor as a two-layer DLN $\beta_{w}=u\odot v$, where $w=(u,v)\in\mathbb{R}^{2d}$ and $\odot$ denotes the (Hadamard) componentwise multiplication. [...]
For $\mu>0$, we initialize the weights so that
$$\textstyle u^{\mu}(0)\odot v^{\mu}(0)=\beta^{0},\qquad u_{i}^{\mu}(0)^{2}-v_{i}^{\mu}(0)^{2}=2\mu,\qquad i\in[d].$$
Equivalently, $u_{i}^{\mu}(0)^{2}=\sqrt{(\beta_{i}^{0})^{2}+\mu^{2}}+\mu$, and $v_{i}^{\mu}(0)^{2}=\sqrt{(\beta_{i}^{0})^{2}+\mu^{2}}-\mu$, for $i\in[d]$, with signs chosen so that $u_{i}^{\mu}(0)v_{i}^{\mu}(0)=\beta_{i}^{0}$.
The first condition ensures that fine-tuning starts from the pretrained predictor, retaining the information acquired before the downstream task. The second controls the imbalance between the two layers.
This imbalance $u_{i}^{\mu}(t)^{2}-v_{i}^{\mu}(t)^{2}$ is preserved along the flow and plays a key role in the implicit bias of the dynamics. We study the regime $\mu\to 0$ with $\beta^{0}$ fixed: the layer imbalance vanishes, not the pretrained predictor.
```

## Remarks

- The source indexes coordinates by $i$; this note writes $j$ for them, as [[Notation for data and models]] does.
- This initialization differs from [[Rebalanced pretraining initialization with a readout scale]]: there the predictor is reset to zero before fine-tuning and pretraining enters through hidden weight scales, while here the predictor stays at the nonzero vector $\beta^0$.
