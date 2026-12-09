---
type: assumption
summary: A one-hidden-layer ReLU network whose first-layer weight vectors have norm at most one and whose readout has an L1 penalty, evaluated by its risk on the data distribution.
axis: [architecture, objective]
source: "[[freeman2016topology]]"
locator: "Section 2.3, Equations (2) and (5) to (8)"
models: ["[[Two-layer network]]"]
review: draft
---

Let $(x, y)$ be drawn from a distribution $\mathcal{D}$ on $\mathbb{R}^d \times \mathbb{R}$ with $\mathbb{E}\lVert x \rVert^2 < \infty$. The network has one hidden layer of $m$ units and computes

$$f(x; \theta) = \beta^\top \varphi\bigl(W^{(1)} x\bigr),$$

where $W^{(1)} \in \mathbb{R}^{m \times d}$ has rows $w_j$ with $\lVert w_j \rVert \le 1$, and $\beta \in \mathbb{R}^m$. Write $\theta = (W^{(1)}, \beta)$. Its **risk** is the oracle risk

$$R(\theta) = \mathbb{E}\left[\left(f(x; \theta) - y\right)^2\right] + \kappa \lVert \beta \rVert_1 ,$$

with $\kappa > 0$. The parameter space $\mathcal{W}$ is the set of such pairs $(W^{(1)}, \beta)$ with every row of $W^{(1)}$ of norm at most one.

> [!notation]
> - $\beta$ — the readout coefficients of the one-hidden-layer network.
> - $\kappa$ — the strength of the $\ell_1$ penalty on the readout.
> - $\mathcal{W}$ — the parameter space of the network: first-layer rows of norm at most one.

## Remarks

- The source calls this the oracle risk and writes it `F_o`; it is the risk on the data distribution, not the average loss on a finite training sample.
- The regularization is a mix of a norm constraint on the first layer and an $\ell_1$ penalty on the readout, as the source notes when it discusses the theorem.
- The source writes the first layer as `W_1` and the readout as `W_2`; they are $W^{(1)}$ and $\beta$ here.
- The source writes the input dimension as `n`; it is $d$ here.
- The source's empirical-risk version replaces the distribution by the empirical measure and is not analysed in the paper.
