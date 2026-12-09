---
type: assumption
summary: A two-layer ReLU network with a large width and a small initialization, trained by gradient descent on the squared loss, stays close to its linearization around initialization.
axis: [architecture, initialization, objective, algorithm, regime]
source: "[[cao2021understanding]]"
locator: "Section 3.2 and Theorem 4.2"
models: ["[[Two-layer network]]"]
review: draft
---

The model is a two-layer ReLU network

$$f(x;\theta)=\frac{1}{\sqrt{m}}\sum_{j=1}^{m}a_j\,\varphi(w_j^\top x),$$

with input $x\in\mathbb{R}^{d+1}$, first-layer weights $w_j$, second-layer weights $a_j$, width $m$, and ReLU activation $\varphi$. It is trained by gradient descent on the squared loss. The regime is the lazy one: $m$ is taken large, the first-layer weights are initialized with small Gaussian entries, and the learning rate is small enough that the parameters stay in a neighbourhood of their initialization during training. The second-layer weights may be fixed, as in Basri et al., or trained, as in Cao et al.

> [!notation]
> - $a_j$ — the second-layer weight of unit $j$.

## Remarks

Basri et al. study the version in which the second-layer weights are fixed to $\pm 1$ and the network has no bias term. Cao et al. train both layers. Neither sets a penalty on the weights.