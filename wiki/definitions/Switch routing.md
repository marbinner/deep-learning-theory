---
type: definition
kind: object
family: routing
summary: "Each token is sent to the single expert with the highest router score, a top-1 choice whose gate is the softmax probability of that expert, with the load kept even by an auxiliary loss."
axis: architecture
source: "[[fedus2021switch]]"
locator: "Section 2.1, Equation (1)-(2); Section 2.2, Equation (4)"
routing: token-choice
top-k: 1
load-balancing: auxiliary-loss
shared-experts: no
review: draft
---

**Switch routing** sends each token of a sequence to the single expert with the highest router score, a top-1 choice introduced by the Switch Transformer. In a layer with $N$ experts $\{E_i\}_{i=1}^{N}$, a token representation $u$ and a router matrix written `W_{r}` in the source, the logits $h(u) = W_r\, u$ are normalized by a softmax over the $N$ experts,

$$g_i(u) = \frac{\mathrm{e}^{h(u)_i}}{\sum_{j=1}^{N} \mathrm{e}^{h(u)_j}},$$

and the token is sent to the expert $i^\star = \arg\max_i\, g_i(u)$: the layer returns that expert's computation on the token, weighted by its gate value,

$$r = g_{i^\star}(u)\, E_{i^\star}(u).$$

The gate value keeps the router differentiable — the gradient reaches it through $g_i(u)$ — although Shazeer et al. (2017) had conjectured that routing to $k>1$ experts was necessary for non-trivial gradients to the routing functions. The load is not balanced by the assignment but by an auxiliary loss added to the training loss, the scaled dot product between the fraction of tokens dispatched to each expert and the fraction of router probability allocated to it; it is minimized under uniform routing, and the paper uses coefficient $10^{-2}$. Each expert has a fixed capacity — the tokens of the batch divided over the experts, times a capacity factor — and a token that overflows it is passed through the residual connection unprocessed. The paper reports that the top-1 choice preserves model quality, reduces routing computation and performs better, and that Switch Transformers outperform the top-2 MoE Transformer and the dense baselines on a speed-quality basis.

> [!notation]
> - $N$ — the number of experts of the layer.
> - $u$ — the token representation the router reads.
> - $E_i$ — the computation of expert $i$; the source writes `E_{i}(x)`.
> - $h(u)$ — the router logits of the token.
> - $g_i(u)$ — the gate value of expert $i$ for the token: its softmax probability; the source writes `p_{i}(x)`.
> - $i^\star$ — the index of the expert with the highest gate value, $\arg\max_i g_i(u)$.
> - $r$ — the routing layer's output on the token.

```quote
Switch Routing: Rethinking Mixture-of-Experts. [...] Contrary to these ideas, we instead use a simplified strategy where we route to only a single expert. We show this simplification preserves model quality, reduces routing computation and performs better. This $k=1$ routing strategy is later referred to as a Switch layer. Note that for both MoE and Switch Routing, the gate value $p_{i}(x)$ in Equation 2 permits differentiability of the router.
```

## Remarks

- The source writes the gate value as `p_{i}(x)`, the router's input as `x` and the layer's output as `y`; this note writes the gate $g_i(u)$, the input $u$ and the output $r$, because the wiki's $p$ is the number of trainable parameters, its $x$ an input and its $y$ a label, and the source's `x` is a token representation, which this note quotes as code. The expert functions are written `E_{i}(x)`, the router variable `W_{r}` and the logits `h(x) = W_{r}\cdot x`, whose dot product this note writes as $W_r\, u$. The layer's output is written there as `y=\sum_{i\in\mathcal{T}}p_{i}(x)E_{i}(x)` over the top-$k$ indices `\mathcal{T}`; for Switch routing $k=1$ and the sum has one term, which this note writes with $i^\star$. The exponential is written `e` in the source and $\mathrm{e}$ here, the wiki's upright constant.
- The paper does not give the routing a numbered definition: the quote above is the passage that states it, in Section 2.1, with the gate value in its Equation (1) and the layer output in its Equation (2).
- The load is kept even by the auxiliary loss of Equation (4) of the paper, which this note names under `load-balancing`; the paper's own hyper-parameter for its coefficient is `α`, which it sets to $10^{-2}$.
- Each expert has a fixed capacity, the tokens of the batch over the number of experts times a capacity factor; a token that arrives when the expert is full is dropped and passed through the residual connection. The paper finds lower drop rates matter for scaling and reports typically less than one percent.
- The paper compares Switch routing with top-2 routing, in which each token is sent to two experts ([[Sparsely-gated mixture of experts]]), and with the balanced assignment of [[BASE layers]], which needs no balancing loss and no capacity factor.
