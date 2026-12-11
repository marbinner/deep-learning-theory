---
type: definition
kind: object
family: routing
summary: "A routing rule for a mixture-of-experts layer in which each expert selects the k tokens with the largest router score for it, so that every expert receives the same number of tokens."
axis: architecture
source: "[[zhou2022mixture]]"
locator: "Section 3.2"
routing: expert-choice
load-balancing: other
review: draft
---

**Expert choice routing** is a routing rule for a mixture-of-experts layer in which the experts choose the tokens rather than the tokens choosing the experts: each expert takes the $k$ tokens with the largest router score for it. Every expert therefore receives exactly $k$ tokens, and a token is taken by as many experts as rank it among their top $k$, which may be none or several.

With $T$ tokens in the batch, $E$ experts and a capacity factor $c$, the number of tokens that each expert takes is

$$k = \frac{T c}{E},$$

so that $c$ is the average number of experts that take one token. Let $Z \in \mathbb{R}^{T \times d}$ be the matrix whose row $j$ is the representation of token $j$, and $U \in \mathbb{R}^{d \times E}$ the weights of the router. The router scores are

$$A = \operatorname{softmax}(Z U) \in \mathbb{R}^{T \times E},$$

with the softmax taken over the experts in each row, and expert $i$ takes the $k$ tokens $j$ for which $A_{j,i}$ is largest. The layer adds to the representation of token $j$ the sum of $A_{j,i}$ times the output of expert $i$ on $Z_j$, over the experts $i$ that took $j$.

> [!notation]
> - $T$ — the number of tokens in the batch.
> - $E$ — the number of experts.
> - $c$ — the capacity factor: the average number of experts that take one token.
> - $Z$ — the matrix of token representations, in $\mathbb{R}^{T \times d}$.
> - $U$ — the weights of the router, in $\mathbb{R}^{d \times E}$.
> - $A$ — the matrix of router scores, in $\mathbb{R}^{T \times E}$.
> - $\operatorname{softmax}$ — the softmax over the experts, applied to each row.

```quote
Different from conventional routing, an expert choice method independently selects top-$k$ tokens for each expert, where $k$ is a fixed expert capacity (i.e. the number of tokens each expert can take). Despite its simplicity, expert choice achieves perfect load balancing by design. It also enables more flexible allocation of model compute since tokens can be received by a variable number of experts.
```

## Remarks

- The source also considers a capped variant, which bounds the number of experts that may take one token by solving an entropy-regularized assignment problem (Section 3.3).
- The load is kept even by the routing rule itself, since every expert takes exactly $k$ tokens; the source imposes no auxiliary loss for load balance (Sections 3.2 and 4.1).
- Each expert selects over all the tokens of the batch, so the rule needs the tokens of a sequence together. The source notes that it might not immediately apply to autoregressive text generation, since its current implementation takes in the past and future tokens to perform the top-$k$ selection, and that it does not immediately apply to serving with a very small batch (Section 6).
- The source sets $c = 2$ in its experiments, which matches the computation per token of top-2 token-choice routing (Section 3.4).
- The source writes the number of tokens as `n`, the number of experts as `e`, the token representations as `X`, the router weights as `W_g` and the scores as `S`.
- Unlike [[Switch routing]] and other token-choice rules, in which each token chooses a fixed number of experts, the number of experts that take a token here varies from token to token.
