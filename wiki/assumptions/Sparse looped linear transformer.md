---
type: assumption
summary: The transformer is a stack of linear self-attention layers whose weights lie in a sparse parameter space and, in the looped case, all layers share the same parameters.
axis: architecture
source: "[[wang2025towards]]"
locator: "Section 3.2 and Section 5, Eq. (12)"
review: draft
---

The transformer is an $L$-layer stack of linear self-attention layers. With layer parameters $(P_l,Q_l)$ and a fixed mask $M$ that separates the query column from the context columns, the prompt $Z_0$ evolves as

$$Z_{l+1} \doteq Z_l + P_l Z_l M (Z_l^\top Q_l Z_l),$$

and the output $\mathrm{TF}_L(Z_0;\theta)$ is minus the bottom-right entry of $Z_L$. For the looped (autoregressive) transformer, all $L$ layers share one parameter pair, drawn from the sparse parameter space $\mathcal{P}_{\mathrm{loop}}$ of the source's Eq. (12): $P$ has a one in its bottom-right entry and only a bottom row block $u$, while $Q$ has only a top-left block $A$.

```quote
Notably, in the parameter space $\Theta$,
different Transformer layers can have different parameters (i.e., different $u$ and $A$).
One special case of $\Theta$ is called the looped (autoregressive) Transformer,
where all Transformer layers are forced to share the same parameters.
We use $\Theta^{\text{Looped}}$, defined as

$\displaystyle\Theta^{\text{Looped}}\doteq\quantity{\qty(P = \mqty[0_{2n \times 2n} & 0_{2n \times 1}\\u & 1],
Q = \mqty[A & 0_{2n \times 1}\\ 0_{1 \times 2n} & 0])^L
\Bigg| u \in\R^{1 \times 2n}, A \in\R^{2n \times 2n}},$

(12)

to denote the parameter space (with sparsity constraints) of the looped Transformer we consider.
```

> [!notation]
> - $Z_l$ — the prompt embedding after $l$ layers; $Z_0$ is the input prompt.
> - $M$ — the fixed mask that separates the query column from the context columns.
> - $P$, $Q$ — the parameter matrices of the linear self-attention update; $P_l$ and $Q_l$ are those of layer $l$.
> - $u$, $A$ — the sparse parameters of a looped transformer: the bottom row block of $P$ and the top-left block of $Q$.
> - $\mathcal{P}_{\mathrm{loop}}$ — the sparse parameter space of the looped transformer; the source writes it `\Theta^{\text{Looped}}`.
> - $\mathrm{TF}_L(Z_0;\theta)$ — the output of the $L$-layer linear transformer; the source writes it `\text{TF}_{L}`.

## Remarks

- The source defines the linear self-attention update in Section 3.2 and the sparse parameter spaces in Eq. (11) and Eq. (12); the looped transformer is the special case in which all layers share one parameter pair.
- The source's parameter space writes the count of states as `n`; this note refers to the finite state space and does not reuse `n` as a symbol.
- The mask has the identity in the context block and zeros in the last row and column; the source defines it in Section 3.2.
- The parameter matrix $P$ is the value reparameterization and $Q$ the reparameterization of the key-query product.
