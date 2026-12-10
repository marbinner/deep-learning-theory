---
type: definition
kind: object
summary: The squared distance between the predicted embedding of one augmented view and the embedding of another, with the target embedding held constant by a stop-gradient.
axis: objective
source: "[[tian2021dynamics]]"
locator: "Equation (1)"
review: draft
---

Let $x$ be an input, $x_1$ and $x_2$ two augmented views of it drawn independently from the augmentation distribution, $z_1 = W^{(1)} x_1$ and $z_2 = W^{(1)} x_2$ their embeddings by an online network, and $P$ a predictor that maps the first embedding to the space of the second. The **stop-gradient prediction loss** is

$$\mathcal{L}(W^{(1)}, P) := \frac{1}{2}\mathbb{E}\left[\lVert P z_1 - \operatorname{sg}(z_2) \rVert^2\right],$$

where the expectation is over the input and its two views, and $\operatorname{sg}$ is the stop-gradient: the target embedding is held constant when the gradient is taken, so only the first term moves with the parameters that produce $z_1$.

```quote
Let ${\bm{f}}_{1}=W{\bm{x}}_{1}\in\mathbb{R}^{n_{2}}$ be the online representation of view $1$, and ${\bm{f}}_{2\mathrm{a}}=W_{\mathrm{a}}{\bm{x}}_{2}\in\mathbb{R}^{n_{2}}$ be the target representation of view $2$. In BYOL, the learning dynamics of $W$ and $W_{p}$ are obtained by minimizing

$$J(W,W_{p}):=\frac{1}{2}\mathbb{E}_{{\bm{x}}_{1},{\bm{x}}_{2}}\left[\|W_{p}{\bm{f}}_{1}-\mathrm{StopGrad}({\bm{f}}_{2\mathrm{a}})\|^{2}_{2}\right],$$

while the dynamics of $W_{a}$ is obtained differently, via an exponential moving average (EMA) of $W$.
```

> [!notation]
> - $P$ — the weight matrix of the predictor, in $\mathbb{R}^{m \times m}$.
> - $z$ — the embedding of an input by the online network.
> - $z_1$, $z_2$ — the embeddings of the two augmented views.
> - $p_{\mathrm{aug}}(\cdot \mid x)$ — the augmentation distribution: the distribution from which an augmented view of the input $x$ is drawn.
> - $\operatorname{sg}$ — the stop-gradient: the target embedding is held constant when the gradient is taken.

## Remarks

- The source writes the loss as `J(W, W_p)`, the target representation as `{\bm{f}}_{2\mathrm{a}}`, and the online network as `W`; this wiki writes $\mathcal{L}(W^{(1)}, P)$, $z_2$ and $W^{(1)}$, and suppresses the identity of the source's target matrix because in the SimSiam case it equals the online weights.
- The value of the loss is the same with and without the stop-gradient; what the stop-gradient changes is the gradient. [[Removing the stop-gradient collapses the linear self-supervised model]] is about the gradient without it.
- The loss has no term that separates the embeddings of different inputs: this is what makes the objective non-contrastive, and it is why the dynamics, and not the loss value alone, decides whether the representation collapses.
- The source uses the same loss for BYOL and SimSiam, where SimSiam removes the exponential moving average and sets the target weights equal to the online weights (Section 2).
