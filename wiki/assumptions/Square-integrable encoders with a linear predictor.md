---
type: assumption
summary: Each of two views has an encoder that may be any square-integrable function, and one square matrix predicts the embedding of either view from that of the other.
axis: architecture
source: "[[arbel2026peira]]"
locator: "Section 3 and Section 4"
review: draft
---

Two views $x_1$ and $x_2$ of one example are embedded by an encoder each, $U(x_1) \in \mathbb{R}^m$ and $V(x_2) \in \mathbb{R}^m$. Any functions with $\mathbb{E}\lVert U(x_1) \rVert^2 < \infty$ and $\mathbb{E}\lVert V(x_2) \rVert^2 < \infty$ are allowed. One matrix $P \in \mathbb{R}^{m \times m}$ predicts each embedding from the other, $P\,U(x_1)$ for $V(x_2)$ and $P\,V(x_2)$ for $U(x_1)$. Training moves the functions $U$ and $V$ themselves, and not the parameters of a network.

```quote
To make the characterizations in this section independent of any particular model architecture, we do not impose parametric restrictions on the encoders. Instead, we work directly in the natural infinite dimensional function spaces of square-integrable encoders, $\mathcal{U}=L^{2}(\mathbb{P}_{X};\mathbb{R}^{k})$, $\mathcal{V}=L^{2}(\mathbb{P}_{Y};\mathbb{R}^{k}),$
```

> [!notation]
> - $x_1$, $x_2$ — the two views of one example, drawn together.
> - $U$ — the encoder of the first view, with values in $\mathbb{R}^m$.
> - $V$ — the encoder of the second view, with values in $\mathbb{R}^m$.
> - $P$ — the weight matrix of the predictor, in $\mathbb{R}^{m \times m}$.

## Remarks

- This is an idealization of a network with unlimited capacity in one respect only: every function can be represented. It does not describe the training of the parameters of a network. A gradient step on parameters moves the function by that gradient passed through the tangent kernel of the network, and here the function moves by the gradient itself.
- The two encoders may differ. The variant with one shared encoder, as in SimSiam, needs two views with the same law and a symmetric joint law (Appendix B.6 of the source).
- The source writes the embedding dimension `k`. The wiki writes $m$, the width of the embedding, as in the [[Linear self-supervised model with a predictor]].
