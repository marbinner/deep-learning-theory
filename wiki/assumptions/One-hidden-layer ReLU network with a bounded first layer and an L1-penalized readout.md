---
type: assumption
summary: A one-hidden-layer ReLU network whose first-layer weight vectors have norm at most one, with an L1 penalty on its readout.
axis: [architecture, objective]
source: "[[baturin2026approximation]]"
locator: "Section 3, Equations (1) and (2)"
models: ["[[Two-layer network]]"]
review: draft
---

The network has one hidden layer of $m$ ReLU units. Its first-layer weights are the rows $w_j$ of $W^{(1)} \in \mathbb{R}^{m \times d}$, each of Euclidean norm at most one, and its readout weights are $\beta \in \mathbb{R}^m$. For an input $x \in \mathbb{R}^d$ it computes

$$\Phi_m(x; W^{(1)}, \beta) = \sum_{j=1}^{m} \beta_j \varphi(w_j^\top x),$$

where $\varphi$ is the [[ReLU]] activation. Its objective is

$$F_m(W^{(1)}, \beta) = R_m(W^{(1)}, \beta) + \lambda \lVert \beta \rVert_1,$$

where $\lambda > 0$, and $R_m(W^{(1)}, \beta) = \mathbb{E}[\ell(y, \Phi_m(x; W^{(1)}, \beta))]$ is the expected loss on the data distribution, written $\ell$ for the per-example loss. The first-layer unit-ball constraint is part of the model: with a penalty only on the readout, the objective would be ill posed under unrestricted rescaling of the first layer.

```quote
For $\vartheta=(W,\theta)\in\mathcal{W}_{m}$, where the rows of $W$ are $w_{1},\ldots,w_{m}$, define

$$\Phi_{m}(x;W,\theta)=\sum_{i=1}^{m}\theta_{i}\operatorname{ReLU}(w_{i}^{\top}x).$$

(1)

The first-layer ball constraint is part of the model. In particular, the objective below would be ill posed under unrestricted positive rescaling of $W$ with a penalty only on $\theta$.

Let $(X,Y)$ have distribution $P$, and let

$$R_{m}(W,\theta)=\mathbb{E}\!\left[\mathcal{L}\!\left(Y,\Phi_{m}(X;W,\theta)\right)\right],\qquad F_{m}(W,\theta)=R_{m}(W,\theta)+\kappa\left\lVert\theta\right\rVert_{1},$$

(2)

where $\kappa>0$.
```

> [!notation]
> - $\Phi_m$ — the output of the width-$m$ network.
> - $\beta$ — the readout weights of the network.
> - $F_m$ — the L1-penalized objective of the width-$m$ network.

## Remarks

- The source writes the first-layer matrix as `W`, the first-layer rows as `w_i`, the readout as `\theta`, the penalty strength as `\kappa` and the input dimension as `n`; they are $W^{(1)}$, $w_j$, $\beta$, $\lambda$ and $d$ here, because the wiki uses $\theta$ for all parameters and $\lambda$ for the strength of a penalty.
- The source calls the parameter pair `\vartheta = (W,\theta)` and the parameter space `\mathcal{W}_m`; the note writes the parameters without a separate symbol.
- [[Single-hidden-layer ReLU network with a sparse readout]] is the same architecture and penalty with the squared oracle risk; the loss of this note is only restricted by [[A convex loss globally Lipschitz in the logit]], and the quadratic loss is not globally Lipschitz.
