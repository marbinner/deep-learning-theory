---
type: definition
kind: object
family: initialization
summary: An initialization of the self-attention weights of a transformer that draws the query, key, value and output-projection matrices so that their products mimic those of pretrained models, one with a positive diagonal and one with a negative.
axis: initialization
source: "[[trockman2023mimetic]]"
locator: "Section 4, Eqs. (1)-(7)"
distribution: gaussian
variance-scaling:
depth-scaled:
review: draft
---

**Mimetic initialization**, as Trockman and Kolter propose it for the self-attention layers of a transformer, draws the weights of one attention head so that the products they form mimic, without any pretraining, the patterns their paper observes in ImageNet-pretrained vision transformers: the product of the query and key weights is close to the identity plus noise, and the product of the value and output-projection weights close to minus the identity plus noise, the source writing the two as `W_Q W_K^T ∝ I + ε` and `W_V W_proj ∝ ε − I` (Section 1). The head acts on token vectors of dimension $d_{\text{model}}$; its query and key projections $P^{\mathrm{q}}, P^{\mathrm{k}} \in \mathbb{R}^{d_{\text{model}} \times d_{\text{key}}}$ and its value and output projections $P^{\mathrm{v}}, P^{\mathrm{o}} \in \mathbb{R}^{d_{\text{model}} \times d_{\text{model}}}$ of [[Multi-head attention]] are drawn as follows. Two matrices $Z_1, Z_2 \in \mathbb{R}^{d_{\text{model}} \times d_{\text{model}}}$ are drawn independently, each with

$$Z_i \sim \mathcal{N}\left(0, \tfrac{1}{d_{\text{model}}} I\right), \qquad i = 1, 2,$$

and, with $\alpha_1, \beta_1, \alpha_2, \beta_2 \in [0,1]$ and the thin singular value decompositions $\alpha_1 Z_1 + \beta_1 I = U_1 \Sigma_1 V_1^\top$ and $\alpha_2 Z_2 - \beta_2 I = U_2 \Sigma_2 V_2^\top$, the projections are set so that

$$P^{\mathrm{q}} (P^{\mathrm{k}})^\top \approx \alpha_1 Z_1 + \beta_1 I, \qquad P^{\mathrm{v}} P^{\mathrm{o}} \approx \alpha_2 Z_2 - \beta_2 I,$$

the query-key product carrying a positive-diagonal component of weight $\beta_1$ and the value-projection product a negative one, the $\alpha$'s the weight of the random part. The paper resamples $Z_2$ for each head. The construction it uses in its experiments models the two products by Eqs. (1)-(2) above and recovers the value and output factors by the singular value decomposition of the first product and the query and key factors by its reduced singular value decomposition of the second (Eqs. (3)-(7)); it uses [[Sinusoidal positional encoding|sinusoidal position embeddings]] with it, and reports that with random instead of sinusoidal ones the initialization loses about 3% accuracy on CIFAR-10. The source prints Eq. (5), the decomposition feeding the reduced SVD of the query and key factors, with $+\beta_2 I$ while its Eq. (2) models the product as $\alpha_2 Z_2 - \beta_2 I$; this note decomposes the matrix Eq. (2) states, so that the two agree.

```quote
To gain more flexibility in the prominence of the diagonal, we instead propose to use a slightly more involved technique. Here, we explicitly model the products as follows: $W_{Q}W_{K}^{T}\approx\alpha_{1}Z_{1}+\beta_{1}I$ (1) $W_{V}W_{proj}^{T}\approx\alpha_{2}Z_{2}-\beta_{2}I$ (2) where $Z_{i}\sim\mathcal{N}(0,\tfrac{1}{d}I)$ and $\alpha_{i},\beta_{i}\in[0,1]$. That is, we explicitly control the tradeoff between the noise $Z_{i}$ and the diagonal $I$ by choosing the parameters $\alpha_{i},\beta_{i}$. In order to recover the factors $W_{V},W_{proj}$, we use the singular value decomposition: [...] and for the low-rank factors $W_{Q},W_{K}^{T}$, the reduced SVD: [...] Note that we resample $Z_{2}$ for each head.
```

> [!notation]
> - $d_{\text{model}}$ — the width of the transformer: the dimension of the token vectors that the attention head acts on. The source writes `d`.
> - $d_{\text{key}}$ — the head dimension: the number of columns of the query and key projections of one head, $d_{\text{key}} = d_{\text{model}} / h$ for $h$ heads. The source writes `k`.
> - $P$ — the learned projections of the attention layer, with a superscript for each: $P^{\mathrm{q}}$, $P^{\mathrm{k}}$, $P^{\mathrm{v}}$ and $P^{\mathrm{o}}$ project the queries, the keys, the values and the output of one head, and every head of the layer shares one $P^{\mathrm{o}}$. The source writes `W_Q`, `W_K`, `W_V`, `W_proj`.
> - $Z$ — the drawn Gaussian matrices of the construction, in $\mathbb{R}^{d_{\text{model}} \times d_{\text{model}}}$, indexed: $Z_1$ and $Z_2$; the source resamples $Z_2$ for each head.
> - $\alpha$ — the weight in $[0,1]$ of the random part of a modeled product: $\alpha_1$ of the query-key product, $\alpha_2$ of the value-projection product.
> - $\beta$ — the weight in $[0,1]$ of the diagonal part of a modeled product: $\beta_1$ of the query-key product, $\beta_2$ of the value-projection product.
> - $U_1$, $\Sigma_1$, $V_1$, $U_2$, $\Sigma_2$, $V_2$ — the factors of the thin singular value decompositions of the two modeled products.
> - $h$ — the number of heads of one attention layer.

## Remarks

- The name covers a family: the paper says it proposes "a class of techniques we call mimetic initialization, in which we attempt to gain some benefits of pretraining by mimicking the surface-level qualities of pretrained models" (Section 8). This entry is the self-attention scheme of the introducing paper.
- The source writes the head dimension as `k = d/#heads`, the query and key weights as `W_Q`, `W_K`, the value and output-projection weights as `W_V`, `W_proj`; this note writes them as $d_{\text{key}}$, $P^{\mathrm{q}}$, $P^{\mathrm{k}}$, $P^{\mathrm{v}}$ and $P^{\mathrm{o}}$, following [[Multi-head attention]], because the wiki's notation reserves $d$ for the input dimension, $k$ for an index and $W$ for the weight matrix of a layer. The source's $d$ is $d_{\text{model}}$ here, and its `W_proj` is the output projection.
- The source states two schemes. The simplest sets $P^{\mathrm{q}} = P^{\mathrm{k}}$ to the same random normal matrix, drawn with entry variance $1/d_{\text{key}}$, and $P^{\mathrm{v}} = Z$, $P^{\mathrm{o}} = -Z$ for one drawn $Z \sim \mathcal{N}(0, \tfrac{1}{d_{\text{model}}} I)$; its downside is that the ratio between the diagonal and the off-diagonal noise is then fixed by the scaling alone. The singular value decomposition technique above trades the noise against the diagonal through the $\alpha$'s and $\beta$'s, and the paper uses it in all its experiments. The CIFAR-10 experiments use $\alpha_1 = \beta_1 = 0.7$ and $\alpha_2 = \beta_2 = 0.4$ (Section 5.1); the language-modeling experiments use $\alpha_1 = 0$, $\beta_1 = 0.5$, $\alpha_2 = \beta_2 = 0.2$ (Section 7).
- The family's `variance-scaling` is empty: the source states no fan-in or fan-out rule. Each drawn matrix has entry variance $1/d_{\text{model}}$, a width scaling of the Gaussian, but what the construction fixes is the product, not a fan; the source gives no reason for the $1/d$, and its one scaling argument (Section 3) is for the head-dimension scaling $1/d_{\text{key}}$ of the simplest scheme: a $d_{\text{model}} \times d_{\text{key}}$ matrix drawn with entry variance $1/d_{\text{key}}$ satisfies $Z Z^\top \approx I$. `depth-scaled` is empty: the source states no depth dependence; it notes that the prominence of the diagonal in pretrained models fades with depth, and that mimicking this gave no improvement (Section 5.1).
- The initialization applies to the query, key, value and projection weights of the self-attention layers alone; the patch embedding and the feed-forward layers keep their usual initialization (Section 5.1). It requires sinusoidal position embeddings, and the paper reports that it is the interaction of the initialization with them that matters (Section 5.1, Table 2).
- The paper reports accuracy gains on from-scratch training: up to 5% on CIFAR-10 and 4% on ImageNet-1k in a ResNet-style pipeline, and smaller gains on language modeling (Sections 5 and 7). It proves no property of the initialization; its explanations — near-identity attention maps, a LayerScale analogy and a convolution analogy — are stated as hypotheses (Section 6).
