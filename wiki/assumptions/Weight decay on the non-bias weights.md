---
type: assumption
summary: The training objective is a data-fitting loss plus half the coefficient times the squared Euclidean norm of every non-bias weight of the network.
axis: objective
source: "[[savarese2019infinite]]"
locator: "Section 2, Eqs. (3) and (10)"
review: draft
---

The training objective for a [[Two-layer ReLU network with a free hidden bias]] is

$$\mathcal{L}(\theta)=J(h_\theta)+\frac{\lambda}{2}\Bigl(\lVert W^{(1)}\rVert_{\mathrm{F}}^2+\lVert w^{(2)}\rVert_2^2\Bigr),$$

where $J$ is a loss functional on the function $h_\theta$ that the network computes, $\lambda>0$ is the strength of the penalty, and the squared norm runs over the first-layer weights $W^{(1)}$ and the second-layer weights $w^{(2)}$ only. The hidden biases $b_i^{(1)}$ and the output bias are **not** penalized. The penalty is the parameter cost of [[Representation cost (definition)]] up to the factor $\lambda$: $C(\theta)=\frac{1}{2}\bigl(\lVert W^{(1)}\rVert_{\mathrm{F}}^2+\lVert w^{(2)}\rVert_2^2\bigr)$.

> [!notation]
> - $J$ — the loss functional on functions, which the objective evaluates at the function the network computes.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert\cdot\rVert_{\mathrm{F}}$.

```quote
Learning an unbounded width ReLU network $h_{\theta}$ by fitting some loss functional $L(\cdot)$ while controlling the norm $C(\theta)$ by minimizing

$$\min_{\theta\in\Theta_{2}}L(h_{\theta})+\lambda\cdot C(\theta)$$

(10)

is thus equivalent to learning a function $f$ while controlling $\overline{R}(f)$:
```

## Remarks

- The bias is left out of the penalty on purpose: the source says that regularizing the hidden biases would substantially change the definitions and results (footnote 2 of Section 2). A ridge penalty on every weight is therefore a different condition, [[Ridge penalty on the weights]].
- The loss $J$ is any functional on the function, not a loss on the parameters; in an experiment it would be the empirical loss on a finite sample ([[savarese2019infinite]], Section 2).
- The condition says nothing about how the parameters are found: it fixes the objective, and a result about the endpoint of a particular algorithm needs a further condition on the algorithm.