---
type: definition
kind: procedure
axis: algorithm
summary: "A modification of stochastic gradient descent that clips the most extreme per-example gradients of each trainable parameter before summing them, so that each update is supported by several examples."
source: "[[chatterjee2020coherent]]"
locator: "Section 3.1"
review: draft
---

**Winsorized stochastic gradient descent** modifies [[Stochastic gradient descent (definition)|stochastic gradient descent]] by replacing the gradient of each trainable parameter with a winsorized sum of per-example gradients. For a minibatch and a parameter coordinate $j$, let $g_{ij} = \partial \ell(f(x_i;\theta), y_i) / \partial \theta_j$ be the gradient of the loss on example $i$ with respect to $\theta_j$. For a fixed $c \in [0,50]$, let $q_j$ be the $c$-th percentile and $r_j$ the $(100-c)$-th percentile of the per-example gradients $g_{ij}$ over the minibatch. The coordinate of the winsorized gradient is

$$g_j^{c} := \sum_{i} \operatorname{clip}(g_{ij}, q_j, r_j),$$

and it is used in place of the ordinary gradient in the update of $\theta_j$ at that step. The source writes the trainable parameter as `w`, the example as `e`, the percentiles as `l_w` and `u_w`, and the gradient as $g_{w}$.

```quote
Our baseline setup is the same as before (§2.1) but we add a new dimension by modifying SGD to update each
parameter with a “winsorized” gradient where we clip the most extreme values (outliers) among all the per-example gradients.
Formally, let $g_{we}$ be the gradient for the trainable parameter $w$ for
example $e$. The usual gradient computation for $w$ is

$$g_{w}=\sum\limits_{e}g_{we}$$

Now let $c\in[0,50]$ be a hyperparameter that controls the level of
winsorization. Define $l_{w}$ to be the $c$-th percentile of $g_{we}$ taken over
the examples. Similarly, let $u_{w}$ be the $(100-c)$-th percentile. Now, compute
the $c$-winsorized gradient for $w$ (denoted by $g_{w}^{c}$) as follows:

$$g_{w}^{c}:=\sum\limits_{e}{\rm clip}(g_{we},l_{w},u_{w})$$

The change to gradient descent is to simply use $g_{w}^{c}$ instead of $g_{w}$ when
updating $w$ at each step.
```

> [!notation]
> - $g$ — the gradient of the loss on one training example with respect to the parameters; $g_{ij}$ is the derivative with respect to the parameter $\theta_j$ on example $i$.
> - $c$ — the percentage of per-example gradients clipped at each end for each parameter, with $0 \le c \le 50$.
> - $q_j$ — the $c$-th percentile of the per-example gradients for parameter coordinate $j$ in the minibatch.
> - $r_j$ — the $(100-c)$-th percentile of those gradients.
> - $\operatorname{clip}(x, q, r)$ — the value of $x$ clipped to the interval $[q, r]$: $q$ if $x<q$, $r$ if $x>r$, and $x$ otherwise.

## Remarks

- In the experiments the percentiles are taken over the examples of the minibatch rather than over the whole training sample (Section 3.1); the definition is stated for a minibatch for that reason.
- $c=0$ is ordinary stochastic gradient descent: no per-example value is clipped.
