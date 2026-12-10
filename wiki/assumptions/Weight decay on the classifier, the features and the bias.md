---
type: assumption
summary: The objective is the cross-entropy loss plus a weight-decay penalty, with a positive coefficient on the last-layer classifier, on the last-layer features and on the last-layer bias.
axis: objective
source: "[[zhu2021geometric]]"
locator: "Section 2.2, Eq. (4)"
review: draft
---

Training minimizes the empirical [[Cross-entropy loss|cross-entropy loss]] on the training examples plus a weight-decay penalty on the last-layer variables,

$$\frac{1}{CN}\sum_{c=1}^{C}\sum_{i=1}^{N}\ell_{\mathrm{CE}}\!\left(W^{(L)} h_{i,c} + b^{(L)},\, y_c\right) + \frac{\lambda_W}{2}\lVert W^{(L)}\rVert_{\mathrm{F}}^2 + \frac{\lambda_H}{2}\sum_{c=1}^{C}\sum_{i=1}^{N}\lVert h_{i,c}\rVert^2 + \frac{\lambda_b}{2}\lVert b^{(L)}\rVert^2 ,$$

with every penalty coefficient positive: $\lambda_W > 0$, $\lambda_H > 0$ and $\lambda_b > 0$. The penalty falls on the last-layer classifier, the features and the bias jointly.

```quote
Based on the unconstrained feature model, we consider a slight variant of (2), given by

$\displaystyle\min_{\mathbf{W},\mathbf{H},\mathbf{b}}\;\underbrace{\frac{1}{Kn}\sum_{k=1}^{K}\sum_{i=1}^{n}\mathcal{L}_{\mathrm{CE}}\left(\mathbf{W}\mathbf{h}_{k,i}+\mathbf{b},\mathbf{y}_{k}\right)\;+\;\frac{\lambda_{\mathbf{W}}}{2}\left\|\mathbf{W}\right\|_{F}^{2}+\frac{\lambda_{\mathbf{H}}}{2}\left\|\mathbf{H}\right\|_{F}^{2}+\frac{\lambda_{\mathbf{b}}}{2}\left\|\mathbf{b}\right\|_{2}^{2}}_{:=f(\mathbf{W},\mathbf{H},\mathbf{b})},$

(4)

with $\mathbf{W}\in\mathbb{R}^{K\times d}$, $\bm{H}=\begin{bmatrix}\bm{h}_{1,1}\cdots\bm{h}_{K,n}\end{bmatrix}\in\mathbb{R}^{d\times N}$ (here, we denote $N=nK$), $\mathbf{b}\in\mathbb{R}^{K}$, and $\lambda_{\bm{W}},\lambda_{\bm{H}},\lambda_{\bm{b}}>0$ are the penalty parameters for the weight decay.
```

> [!notation]
> - $C$ — the number of classes.
> - $c$ — the index of a class.
> - $N$ — the number of training examples in a class.
> - $h$ — a last-layer feature vector.
> - $\mathrm{F}$ — the Frobenius norm, in $\lVert\cdot\rVert_{\mathrm{F}}$.
> - $\ell_{\mathrm{CE}}$ — the cross-entropy loss of a classifier output and a one-hot label.

## Remarks

- [[zhu2021geometric]] justify the penalty on the features by the bound on the energy of the features through the energy of the weights at every layer, when the inputs are bounded, so that penalizing the network's parameters penalizes the features implicitly (their Section 2.2).
- In practice weight decay is imposed on all the network parameters; in the model it falls only on the last-layer variables.
- [[No explicit regularization]] is the opposite condition: the average loss alone, with no penalty. The two cannot hold together.
