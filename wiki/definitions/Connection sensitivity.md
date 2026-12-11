---
type: definition
kind: quantity
summary: A score for a connection, the magnitude of the derivative of the training objective with respect to a multiplicative indicator of the connection, normalized over all connections.
source: "[[lee2019snip]]"
locator: "Section 4.1, Eq. (6)"
review: draft
---

Let $\mathcal{L}$ be the training objective of a network with parameters $\theta \in \mathbb{R}^p$, and let $c \in \{0,1\}^p$ be indicators of which connections are present, so that the network computes with the parameters $c \odot \theta$. Write $g_j$ for the derivative of the objective with respect to the indicator of connection $j$ at $c = \mathbf{1}$,

$$g_j = \left. \frac{\partial \mathcal{L}(c \odot \theta)}{\partial c_j} \right\rvert_{c = \mathbf{1}} = \theta_j \, \frac{\partial \mathcal{L}}{\partial \theta_j} .$$

The **connection sensitivity** of connection $j$ is the magnitude of $g_j$, normalized over all connections:

$$s_j = \frac{\lvert g_j \rvert}{\sum_{k=1}^{p} \lvert g_k \rvert} .$$

It is a score of how much the loss changes when the connection is removed, to first order, and not the gradient with respect to the weight, which measures the change under an additive perturbation.

> [!notation]
> - $c$ — the vector of connection indicators: $c_j$ is one when connection $j$ is present and zero when it is pruned.
> - $g_j$ — the derivative of the training objective with respect to the indicator $c_j$, at every indicator equal to one.
> - $s_j$ — the connection sensitivity of connection $j$.

```quote
Notably, our interest is to discover important (or sensitive) connections in the architecture, so that we can prune unimportant ones in single-shot, disentangling the pruning process from the iterative optimization cycles. To this end, we take the magnitude of the derivatives $g_{j}$ as the saliency criterion. Note that if the magnitude of the derivative is high (regardless of the sign), it essentially means that the connection $c_{j}$ has a considerable effect on the loss (either positive or negative), and it has to be preserved to allow learning on $w_{j}$. Based on this hypothesis, we define connection sensitivity as the normalized magnitude of the derivatives:
```

## Remarks

- The source writes the weight vector as `w`, the indicators as `c`, the derivative as `g_j` and the sensitivity as `s_j`; this page keeps $c$, $g_j$ and $s_j$ and writes the parameters as $\theta$, which is the wiki's symbol for all trainable parameters.
- The normalization makes the scores sum to one, so that keeping the highest scores keeps a chosen number of connections whatever the scale of the objective. The source keeps the top `κ` connections and sets the indicator of the others to zero (Section 4.1, Eq. (7)).
- The score can be computed for every connection in one forward-backward pass through automatic differentiation, which is what makes single-shot pruning at initialization possible (Section 4.1).
- The source's later experiments compute the score on one mini-batch of training data, so the score depends on the data and on the initialization at which it is evaluated (Section 5).
