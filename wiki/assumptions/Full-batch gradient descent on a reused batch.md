---
type: assumption
summary: A single fixed batch is used in every step of full-batch gradient descent on the first layer, with a ridge penalty and no resampling.
axis: algorithm
source: "[[dandi2024benefits]]"
locator: "Section 2 and Eq. (5)"
review: draft
---

A fixed dataset of $n$ examples $\{(x_\nu,y_\nu)\}_{\nu=1}^n$ is drawn once. Starting from $W^0$, the first-layer weights are updated for $t = 0, \dots, T-1$ by full-batch gradient descent on the same empirical squared loss at every step, with learning rate $\eta$ and explicit ridge penalty $\lambda$:

$$w_i^{t+1} = (1 - \eta\lambda) w_i^t - \eta \sum_{\nu=1}^{n} \nabla_{w_i} \ell\bigl(f(x_\nu; W^t, a), y_\nu\bigr).$$

The second-layer weights $a$ are held fixed. The same batch $\{(x_\nu,y_\nu)\}$ enters every update, so the number of gradient evaluations can exceed the number of distinct examples.

```quote
Let $\mathcal{D}$ be the set of data $\{\mathbf{z}_{\nu}\in{\mathbb{R}}^{d},y_{\nu}\}_{\nu\in[n]}$. [...] Subsequently, with $\mathbf{a}$ fixed, the first layer weights $W=\{\mathbf{w}_{i}\}_{i\in[p]}$ are learned using gradient descent, producing the following sequence of iterates up to a final time $T$:

$\displaystyle\mathbf{w}_{i}^{(\!t+1\!)}\!=\!(1\!-\!\eta\lambda)\mathbf{w}^{(\!t\!)}_{i}\!-\!\eta\!\sum_{\nu=1}^{n}\!\nabla_{\!\!\mathbf{w}^{(\!t\!)}_{i}}\mathcal{L}\!\left(\!\frac{W^{(t)}\mathbf{z}_{\nu}}{\sqrt{d}},f^{\star}(\mathbf{z}_{\nu})\!\!\right)$

(5)

where $\eta\!\in\!\mathbb{R}$ is the learning rate and $\lambda\!\in\!\mathbb{R}$ is the explicit regularisation.
```

> [!notation]
> - $T$ — the number of gradient steps.
> - $a$ — the fixed output-weight vector.
> - $\nu$ — the index over the $n$ examples of the fixed batch.

## Remarks

- This is the algorithm of [[dandi2024benefits]]; the source writes the hidden-layer width as `p`, the input as `z`, and the target as $f^\star$. The wiki writes $m$ for the width and $x$ for the input.
- In contrast with [[One full-batch gradient step then ridge regression on a fresh batch]], the batch here is not refreshed between gradient steps; the empirical loss and the pre-activations remain correlated with the same examples across steps. This correlation is what produces the "hidden progress" that allows a direction to be learned at the second step.
