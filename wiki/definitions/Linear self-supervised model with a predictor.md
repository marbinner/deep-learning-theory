---
type: definition
kind: object
summary: A bias-free linear online network and predictor, trained to make the embedding of one augmented view predict the embedding of another, the model in which non-contrastive learning is analysed exactly.
axis: architecture
source: "[[tian2021dynamics]]"
locator: "Section 2"
review: draft
---

A **linear self-supervised model with a predictor** is a bias-free linear online network together with a bias-free linear predictor that acts on its output.

The online network is one weight matrix $W^{(1)} \in \mathbb{R}^{m \times d}$: it embeds an input $x \in \mathbb{R}^d$ as $z = W^{(1)} x$. An input is drawn from a data distribution, and its two augmented views $x_1$ and $x_2$ are drawn independently from the augmentation distribution $p_{\mathrm{aug}}(\cdot \mid x)$. The online network embeds them as

$$z_1 = W^{(1)} x_1, \qquad z_2 = W^{(1)} x_2,$$

and the predictor is a second matrix $P \in \mathbb{R}^{m \times m}$ that maps $z_1$ towards $z_2$. The parameters $W^{(1)}$ and $P$ are trained on the [[Stop-gradient prediction loss]] by [[Gradient flow (definition)|gradient flow]]. In the case analysed here the target network is a copy of the online network, so the model is SimSiam; the BYOL model of the source adds a target matrix that follows $W^{(1)}$ by an exponential moving average.

```quote
To obtain analytic and conceptual insights into non-contrastive SSL we analyze a simple, bias-free linear BYOL model where the online, target and predictor networks are specified by the weight matrices $W\in\mathbb{R}^{n_{2}\times n_{1}}$, $W_{p}\in\mathbb{R}^{n_{2}\times n_{2}}$ and $W_{\mathrm{a}}\in\mathbb{R}^{n_{2}\times n_{1}}$ respectively (Fig. 1). Let ${\bm{x}}\in\mathbb{R}^{n_{1}}$ be a data point drawn from the data distribution $p({\bm{x}})$ and let ${\bm{x}}_{1}$ and ${\bm{x}}_{2}$ be two augmented views of ${\bm{x}}$: ${\bm{x}}_{1},{\bm{x}}_{2}\sim p_{\mathrm{aug}}(\cdot|{\bm{x}})$ where $p_{\mathrm{aug}}(\cdot|{\bm{x}})$ is the augmentation distribution.
```

## Remarks

- The source writes the input dimension as `n_1` and the embedding width as `n_2`, and its online weight matrix as `W`; this wiki writes $d$ and $m$, and the online map as $W^{(1)}$, because a linear map is layer $1$ of the model and $W^{(l)}$ is the weight matrix of layer $l$ throughout the wiki.
- The source's target network weights are `W_{\mathrm{a}}`; in the SimSiam case treated here they equal the online weights, so the target needs no symbol of its own.
- Neither map has a bias term, as in the source. The width $m$ of the embedding is the number of units of the online network, and $P$ is square because it maps the embedding to itself.
- The model is the non-contrastive counterpart of the [[Linear contrastive embedding model]]: two views and one linear embedding, but no negative examples, so nothing in the loss itself pushes different inputs apart.
- The source states the model as a bias-free linear BYOL model and then analyses the SimSiam case by setting the target weights equal to the online weights (Section 2). The source's experiments use ResNet-18 and ResNet-50 backbones, which the model does not describe.
