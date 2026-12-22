---
type: definition
kind: object
axis: architecture
summary: An attention layer in which each head has one trained vector that scores the tokens, and the output is the plain average of the heads' outputs, with no value matrices.
source: "[[sagitova2026specialization]]"
locator: "Section II.2, Eq. (3)"
architectures: ["[[Transformers]]"]
review: draft
---

The layer has $J$ heads. Head $h$ has one trained vector $w_h\in\mathbb R^d$, the **attention vector**, which gives token $z_s$ the score $w_h^\top z_s$. The scores become attention weights $\alpha_{hs}$, and the output is the average over the heads

$$\hat y=\frac1J\sum_{h=1}^{J}\sum_{s}\alpha_{hs}\,z_s .$$

With the **softmax**, $\alpha_{hs}=\mathrm{e}^{w_h^\top z_s}/\sum_{s'}\mathrm{e}^{w_h^\top z_{s'}}$. The source also studies three variants:

- **softmax-1** adds $\mathrm{e}^{b_h}$ to the denominator, with a trained bias $b_h$, and multiplies every head by one trained scale $v$, so that a head can switch itself off on a sequence;
- **softmax-v** multiplies the output of head $h$ by a trained weight $v_h$ that does not depend on the sequence;
- the **Bayes-softmax** divides the exponentials $\mathrm{e}^{w_h^\top z_s+b_h}$ by one sum over all heads and tokens, so that the heads compete for the total weight.

```quote
We consider the class of estimators [...] As to the choice of the activation function $\sigma$, we focus on the three following cases: Softmax, the standard choice. For a head $h$ it is defined by [...] It does not depend on $b$ or $v$, and the heads only interact by uniformly aggregating their outputs.
```

> [!notation]
> - $J$ — the number of heads.
> - $h$ — the index of a head, from $1$ to $J$.
> - $z_s$ — the token at position $s$, a vector in $\mathbb R^d$.
> - $s$ — a position in the sequence.
> - $T$ — the number of tokens of a sequence.
> - $\alpha_{hs}$ — the attention weight that head $h$ gives to the token at position $s$.
> - $v$ — the trained scale of the output: one number in the softmax-1, one number $v_h$ for each head in the softmax-v.

## Remarks

- The source reads the layer as cross-attention with a query that does not depend on the sequence: the vector $w_h$ is then a product of the key matrix and the query of the head.
- There are no value matrices, no output projection and no residual connection.
- The source writes $J$ as `H` and $w_h$ as `k_h`.
