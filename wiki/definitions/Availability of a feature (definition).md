---
type: definition
kind: quantity
summary: "How easily a feature can be extracted from the input: in the framework of Hermann et al. 2024, its amplification in the input and the complexity of inverting its embedding."
source: "[[herrmann2024foundations]]"
locator: "Section 3"
review: draft
---

The **availability** of a feature is how easily the feature can be extracted from the input, in the sense of [[herrmann2024foundations]]. The source does not define availability by a formula but instantiates it with two factors in a generative framework: the **amplification** $\alpha_i$ of feature $i$, a scaling factor on its embedding $\alpha_i \boldsymbol{w}_i z_i$ into the input space, which covers manipulations of redundancy and magnitude; and the **nesting** $g_i$, the number of tanh layers of a random fully connected network that the embedding of the feature passes through before it is added to the input, which measures how complex an inversion is needed to recover the feature. A feature with a larger amplification or a smaller nesting is the more available one. The framework treats availability as a hypothesis about the input — it is manipulated, not measured — and the source tests it against model behaviour.

```quote
We posit two factors that influence availability of feature $i$, its amplification $\alpha_{i}$ and its nesting $\eta_{i}$. Amplification $\alpha_{i}$ is a scaling factor on an embedding, $\boldsymbol{e}_{i}=\alpha_{i}\boldsymbol{w}_{i}z_{i}$, where $\boldsymbol{w}_{i}\in\mathbb{R}^{d}$ is a feature-specific random unit vector. Amplification includes manipulations of redundancy (replicating a feature) and magnitude (increasing a feature's dynamic range). Nesting $\eta_{i}$ is a factor that determines ease of recovery of a latent feature from an embedding.
```

> [!notation]
> - $z$ — the $i$-th latent feature of the generative framework of [[herrmann2024foundations]]; the subscript $\mathrm{s}$ names the feature that may be the shortcut and $\mathrm{c}$ the core feature.
> - $\alpha_i$ — the amplification of feature $i$: the scaling factor on its embedding, which includes replicating the feature or increasing its dynamic range.
> - $g_i$ — the nesting of the feature: the number of tanh layers, of a random fully connected network, that its embedding passes through; the larger, the harder to recover. The source writes $\eta_i$ for it, which the wiki reserves for the learning rate, so the prose reads $g_i$ and the quote keeps $\eta_i$.
> - $\boldsymbol{w}_i$ — the feature-specific random unit vector along which the embedding of the feature lies in the input space.
> - $\boldsymbol{e}_i$ — the embedding of the feature before nesting: $\alpha_i \boldsymbol{w}_i z_i$, where $z_i$ is the value of the feature itself.
> - $a_i$ — the amplification of feature $i$ in the two-dimensional latent space; the same as $\alpha_i$ of the generative framework.
> - $\mathrm{s}$ — the shortcut: the label of the latent feature that may be the shortcut.
> - $\mathrm{c}$ — the core: the label of the latent feature that determines the class.

## Remarks

- Availability is a property of the feature and the input encoding, not of the label: two features can have the same [[Predictivity of a feature (definition)]] and differ in availability, and the models the source studies then prefer the more available one ([[A deeper and more nonlinear network over-relies on the more available feature]]).
- The source hypothesizes that texture and image background are more available than object shape because of their large pixel footprint, and its synthetic-image experiment instantiates availability as the size of the object in the image ([[ResNet-18 prefers the object with the larger pixel footprint]]).
- The theorems of [[herrmann2024foundations]] state availability through the amplification $a_i$ of the two-dimensional latent feature (written $\alpha$ in the generative section, $a$ in the theory section of the source): the more available feature is the one with the larger amplification.