---
type: definition
kind: procedure
summary: A feature map that is updated by gradient descent on the next step's training loss, with a finite rate, rather than held fixed as in kernel gradient descent.
axis: algorithm
source: "[[shan2021theory]]"
locator: "Section 4.1, Eq. (5)"
review: draft
---

**Optimal feature evolution** is a model of a kernel method whose feature map moves during training. Let the kernel on the training inputs be $\Psi_t^\top \Psi_t$, with $\Psi_t \in \mathbb{R}^{q \times n}$ the feature map, $q$ the number of features and $n$ the number of training examples, and let the training loss be the [[Squared loss]] of the outputs. At each step the feature map is updated by gradient descent on the loss of the *next* step,

$$\Psi_{t+1} = \Psi_t - \gamma \left.\frac{\partial \mathcal{L}(\Psi)}{\partial \Psi}\right|_{\Psi_t},$$

where $\mathcal{L}$ is the training objective at the next step and $\gamma \ge 0$ is the feature learning rate. The features are updated to make the next step's loss smaller, and $\gamma$ bounds how far they may move in one step. The case $\gamma = 0$ is [[Kernel gradient descent|kernel gradient descent]] with a fixed kernel.

> [!notation]
> - $\Psi_t$ — the feature map at time $t$: the matrix whose columns are the feature vectors of the training inputs, so that $\Psi_t^\top \Psi_t$ is the kernel on them.
> - $q$ — the number of features, the number of rows of the feature map.
> - $\gamma$ — the feature learning rate, which sets how fast the features move.

```quote
In order to formulate a toy model of “optimal” feature evolution for accelerating learning, we consider the case where the feature map is explicitly updated via gradient descent on $\mathcal{L}_{t+1}$ to accelerate learning, i.e.

$$\bm{\Psi}_{t+1}=\bm{\Psi}_{t}-\gamma\frac{\partial L_{t+1}}{\partial\bm{\Psi}}|_{\bm{\Psi}_{t}}.$$

(5)

Here, $\gamma$ is a scalar which we hereafter refer to as the “feature learning rate”.
```

## Remarks

- The source writes the feature map with one row per example in its main text and with one column per example in Appendix B, and writes the kernel as `\Psi^T \Psi` in both; this note follows Appendix B, with $\Psi_t \in \mathbb{R}^{q \times n}$ and one column per training example.
- The source writes `P` for the number of examples and `Q` (main text) or `N` (Appendix B) for the number of features; this note writes $n$ and $q$.
- The procedure is not a network and not an optimizer for one: it is a model of how the kernel of a network could move to accelerate training, used to say what alignment is good for. The source calls it the optimal feature evolution (OFE) model.
- The source assumes a mean squared error loss in this section.
