---
type: definition
kind: procedure
axis: algorithm
summary: MEMIT inserts a batch of key-value associations into a range of MLP projection matrices by spreading the residual of each new association over the layers and solving one least-squares update per layer.
source: "[[meng2023mass]]"
locator: "Sections 4.2 and 4.3"
review: draft
---

**MEMIT** inserts many associations into a transformer at once. For each new association it first computes a target hidden state $z_i$ at the last subject token of a chosen layer $L$, by gradient descent on the probability of the new object. It then spreads the residual $z_i - g_i^L$ evenly over a range $\mathcal{R}$ of critical MLP layers, from the first layer of $\mathcal{R}$ up to $L$, and at each layer $l$ applies the batch update

$$\Delta^l = \varrho^l (A^l)^\top \left(\Gamma^l + A^l (A^l)^\top\right)^{-1}, \qquad \varrho^l = D^l - W^l A^l,$$

where $A^l$ holds the keys and $D^l$ the desired values at that layer, $\Gamma^l$ is the uncentered covariance of the keys already stored there, and $W^l$ is the layer's projection matrix. The activations are recollected after each layer because an update to one layer changes the inputs to the next.

```quote
MEMIT inserts memories by updating transformer mechanisms that have recently been elucidated using causal mediation analysis (Meng et al., 2022). In GPT-2 XL, we found that there is a sequence of critical MLP layers $\mathcal{R}$ that mediate factual association recall at the last subject token $S$ (Figure 2). MEMIT operates by (i) calculating the vector associations we want the critical layers to remember, then (ii) storing a portion of the desired memories in each layer $l\in\mathcal{R}$.
```

> [!notation]
> - $\mathcal{R}$ — the range of critical MLP layers over which a MEMIT update is spread.
> - $z_i$ — the target hidden state that encodes the $i$-th new association.
> - $g_i^l$ — the hidden state at the last subject token and layer $l$.
> - $\Delta^l$ — the change made to the projection matrix at layer $l$.
> - $A^l$ — the matrix whose columns are the keys of the new associations at layer $l$.
> - $D^l$ — the matrix whose columns are the desired values of the new associations at layer $l$.
> - $\varrho^l$ — the residual matrix $D^l - W^l A^l$ of the new associations at layer $l$.
> - $\Gamma^l$ — the uncentered covariance of the keys already stored at layer $l$.

## Remarks

The source writes the layer's projection matrix as `W^l_{out}`, the residual as `R`, the key and value matrices as `K^l` and `M^l`, and the covariance as `C_0`. This note writes them $W^l$, $\varrho^l$, $A^l$, $D^l$ and $\Gamma^l$, because $R$ is the wiki's risk and $K$ its kernel, and the letters of the rank-one definition are kept for that definition. The source's `lambda` in the covariance estimate is a hyperparameter that balances new and old associations, typically $1.5 \times 10^4$; it is not the ridge penalty of the wiki.
