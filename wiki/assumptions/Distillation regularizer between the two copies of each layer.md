---
type: assumption
axis: objective
summary: The training objective is the squared loss plus a penalty that ties the two trainable copies of each layer's weights to each other and to zero.
source: "[[allen2020backward]]"
locator: "Section 2.2, the display defining the regularizer; Eq. (2.3)"
review: draft
---

The objective minimized in training is the [[squared loss]] of the re-parameterized network plus a regularizer that ties the two trainable copies $A_\ell$ and $D_\ell$ of each layer's weights to each other and penalizes their Frobenius norm, with the four penalties of the display defining the regularizer in Section 2.2 of the source and weights $\lambda_{3,\ell}$, $\lambda_{4,\ell}$, $\lambda_{5,\ell}$ and $\lambda_{6,\ell}$ at layer $\ell$:

$$\mathrm{Reg}(A, D) = \sum_{\ell=2}^{L} \lambda_{3,\ell} \lVert D_{\ell,\ell-1}^\top D_{\ell \lhd} - A_{\ell,\ell-1}^\top A_{\ell \lhd} \rVert_{\mathrm{F}}^2 + \sum_{\ell=2}^{L} \lambda_{4,\ell} \lVert D_{\ell,\ell-1}^\top D_{\ell,\ell-1} - A_{\ell,\ell-1}^\top A_{\ell,\ell-1} \rVert_{\mathrm{F}}^2 + \sum_{\ell=2}^{L} \lambda_{5,\ell} \lVert D_\ell^\top D_\ell - A_\ell^\top A_\ell \rVert_{\mathrm{F}}^2 + \sum_{\ell=2}^{L} \lambda_{6,\ell} \bigl(\lVert D_\ell \rVert_{\mathrm{F}}^2 + \lVert A_\ell \rVert_{\mathrm{F}}^2\bigr),$$

where $A_{\ell \lhd}$ and $D_{\ell \lhd}$ collect the matrices of layer $\ell$ other than the one from layer $\ell-1$. The first three sums make the two copies of each layer agree, so that the second copy's Gram matrix is a low-rank approximation of the first's; the last is weight decay on both.

```quote
As mentioned earlier, to perform knowledge distillation, we add a regularizer to ensure $\mathbf{W}_{\ell}^{\top}\mathbf{W}_{\ell}\approx\mathbf{K}_{\ell}^{\top}\mathbf{K}_{\ell}$ so that $\mathbf{K}_{\ell}^{\top}\mathbf{K}_{\ell}$ is a low-rank approximation of $\mathbf{W}_{\ell}^{\top}\mathbf{W}_{\ell}$. (This also implies $\mathbf{Sum}(F_{\ell}(x))\approx\mathbf{Sum}(\sigma(S_{\ell}(x)))$.)
Specifically, we use the following training objective:

$\displaystyle\widetilde{\mathbf{Obj}}(x;\mathbf{W},\mathbf{K})$
$\displaystyle=\widetilde{\mathbf{Loss}}(x;\mathbf{W},\mathbf{K})+\mathbf{Reg}(\mathbf{W},\mathbf{K})$

where the $\ell_{2}$ loss is $\widetilde{\mathbf{Loss}}(x;\mathbf{W},\mathbf{K})=(G^{\star}(x)-\widetilde{F}(x))^{2}$ and

$\displaystyle\mathbf{Reg}(\mathbf{W},\mathbf{K})$
$\displaystyle=\textstyle\sum_{\ell=2}^{L}\lambda_{3,\ell}\left\|\mathbf{K}_{\ell,\ell-1}^{\top}\mathbf{K}_{\ell\lhd}-{\mathbf{W}}_{\ell,\ell-1}^{\top}{\mathbf{W}}_{\ell\lhd}\right\|_{F}^{2}+\sum_{\ell=2}^{L}\lambda_{4,\ell}\left\|\mathbf{K}_{\ell,\ell-1}^{\top}\mathbf{K}_{\ell,\ell-1}-{\mathbf{W}}_{\ell,\ell-1}^{\top}{\mathbf{W}}_{\ell,\ell-1}\right\|_{F}^{2}$

$\displaystyle\textstyle+\sum_{\ell=2}^{L}\lambda_{5,\ell}\left\|\mathbf{K}_{\ell}^{\top}\mathbf{K}_{\ell}-{\mathbf{W}}_{\ell}^{\top}{\mathbf{W}}_{\ell}\right\|_{F}^{2}+\sum_{\ell=2}^{L}\lambda_{6,\ell}\left(\|\mathbf{K}_{\ell}\|_{F}^{2}+\|\mathbf{W}_{\ell}\|_{F}^{2}\right)\kern 5.0pt.$
```

> [!notation]
> - $A_{\ell,j}$ — the first trainable matrix of layer $\ell$ of the re-parameterized learner network, from layer $j$.
> - $D_{\ell,j}$ — the second trainable copy of the matrix of layer $\ell$ from layer $j$, distilled from $A_{\ell,j}$.
> - $\mathrm{Reg}$ — the regularizer of the training objective.
> - $\lVert \cdot \rVert_{\mathrm{F}}$ — the Frobenius norm.

## Remarks

- The source writes the first trainable matrix as `W` and the second as `K`; this note writes them $A$ and $D$, because the wiki's $W$ is the weight matrix of a layer and its $K$ is a kernel.
- The weights $\lambda_{3,\ell}$, $\lambda_{4,\ell}$ and $\lambda_{5,\ell}$ are the strength of the penalty that ties the two copies together, and $\lambda_{6,\ell}$ is the weight decay; the source sets them as in Eq. (4.1), and the weight decay decreases during training as the target error is halved.
- The source reports that the first three regularizers play no part in backward feature correction, because they couple only the two copies of one layer; the correction comes from SGD itself.
