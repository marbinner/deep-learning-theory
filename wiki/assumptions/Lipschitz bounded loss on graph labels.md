---
type: assumption
summary: The graph-classification loss is non-negative, Lipschitz in the network output, and bounded in sup norm.
axis: objective
source: "[[maskey2022generalization]]"
locator: "Section 3.2"
review: draft
---

For graph classification with class labels $y\in\{1,\dots,\Gamma\}$, the per-graph loss $\ell(\hat y,y)$ maps a network output $\hat y$ and a class label to a non-negative real number, is Lipschitz in $\hat y$ with constant $\alpha_\ell$, and is bounded in sup norm, $\lVert\ell\rVert_\infty<\infty$.

```quote
We consider a graph classification task with a training set $\mathcal{T}=(\mathbf{x}^{i}=(G^{i},\mathbf{f}^{i}),\mathbf{y}^{i})_{i=1}^{m}$ and $\Gamma$ classes. The graphs and graph features in $\mathcal{T}$ are drawn i.i.d. from a probability distribution $\mu_{\mathcal{G}}(\mathbf{x},\mathbf{y})$ as described in Subsection 2.4. We recall that the distribution that samples the size of the graph is denote by $\nu$.

Given a MPNN with pooling, $\Theta^{P}$, and its output dimension $\mathbb{R}^{F_{T}}$, we consider a non-negative loss function
$\mathcal{L}:\mathbb{R}^{F_{T}}\times\{1,\ldots,\Gamma\}\to[0,\infty)$.
Additionally, we assume that $\mathcal{L}$ is Lipschitz continuous with Lipschitz constant $L_{\mathcal{L}}$. Note that although the cross-entropy loss, a popular choice for loss function in classification tasks, is not Lipschitz-continuous, cross-entropy composed on softmax is.
[...]
$\displaystyle\mathbb{E}_{\mathcal{T}\sim p^{m}}\left[\sup_{\Theta\in\mathrm{Lip}_{L,B}}\Big(R_{emp}(\Theta^{P})-R_{exp}(\Theta^{P})\Big)^{2}\right]\leq\frac{2^{\Gamma}8\|\mathcal{L}\|_{\infty}^{2}\pi}{m}$
```

> [!notation]
> - $\Gamma$ — the number of classes.
> - $\alpha_\ell$ — the Lipschitz constant of the loss in the prediction; the source writes it `$L_{\mathcal{L}}$`.

## Remarks

The source writes the total training objective as $\mathcal{L}(\theta)$ and the per-graph loss also as $\mathcal{L}$; this note uses $\ell$ for the per-graph loss. The source notes that cross-entropy is not Lipschitz, although cross-entropy composed with softmax is, making the condition compatible with standard classification losses.
