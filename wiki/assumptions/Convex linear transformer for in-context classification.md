---
type: assumption
summary: The model is a single-layer linear transformer with a convex parameterization whose query prediction is a bilinear function of the prompt labels and a trained matrix.
axis: architecture
source: "[[frei2024trained]]"
locator: "Section 3.2, Eq. (3.2)"
review: draft
---

The model is a single-layer linear transformer with the convex parameterization whose prediction for the query $x_{k+1}$ of a prompt of $k$ labelled examples is

$$\hat y = \left(\frac{1}{k}\sum_{i=1}^{k} y_i x_i\right)^\top A x_{k+1},$$

for a trained matrix $A$.

```quote
Due to the product of matrices appearing above, the resulting objective function is non-convex, which makes the analysis of its training dynamics complex. In this work, we follow [Wu+24, KNS24] and instead consider a convex parameterization of the linear transformer which results from taking $w_{21}^{KQ}=w_{21}^{V}=0$ and setting $w_{22}^{V}=1$. This results in the following prediction for the label of $x_{N+1}$,

$$\widehat{y}(E;W)=\left(\frac{1}{N}\sum_{i=1}^{N}y_{i}x_{i}\right)^{\top}Wx_{N+1}.$$

(3.2)

That is, $\widehat{y}(E;W)$ corresponds to the predictions coming from a linear predictor trained by one step of gradient descent on the logistic or squared loss (initialized at 0) but where the parameter $W$ is a (learned) matrix preconditioner. Prior work by [ZFB24] showed that when a single-layer linear transformer architecture is trained by gradient flow on linear regression tasks, it learns a function of the same type, where the preconditioner
was found to correspond to the inverse covariance matrix of the pretraining data.
```

> [!notation]
> - $\hat y$ — the model's scalar prediction for the query label.
> - $A$ — the trained matrix parameter of the convex linear transformer; the source writes it `W`.
