---
type: definition
kind: object
family: routing
summary: "A routing rule in which a linear router scores each token and the $C$ tokens with the largest scores take the block's self-attention and MLP while the rest pass around it by a residual connection, under a static compute budget."
axis: architecture
source: "[[raposo2024mixture]]"
locator: "Section 3.4, Equation (1)"
routing: expert-choice
top-k:
load-balancing: other
shared-experts: no
review: draft
---

**Mixture of depths** is the routing rule of the Mixture-of-Depths transformer ([[raposo2024mixture]]), in which a router decides, per block and per sequence, which tokens take the block's computation and which pass it by. Each block offers every token two paths: the expensive one, the block's self-attention and the subsequent MLP, and a residual connection that leaves the token unchanged. A linear router gives every token of the sequence one scalar score; the $C$ tokens with the largest scores take the block, and the remaining $N - C$ tokens pass by the residual connection, where $N$ is the number of tokens of the sequence and $C < N$ is the block's capacity, fixed before training. With $u_j^l$ the representation of token $j$ entering block $l$, $s_j^l$ its router score, $q$ the router's weight vector and $P_\beta(\mathcal{Q}^l)$ the $\beta$-th percentile of the scores of the sequence at that block, with $\beta = 1 - C/N$, the block's output is

$$u_j^{l+1} = \begin{cases} s_j^l\, \mathrm{B}(\mathcal{U}^l) + u_j^l, & \text{if } s_j^l > P_\beta(\mathcal{Q}^l), \\ u_j^l, & \text{if } s_j^l < P_\beta(\mathcal{Q}^l), \end{cases}$$

where $\mathcal{U}^l$ is the set of the $C$ selected tokens and $\mathrm{B}$ the block's computation. The router score of a token is

$$s_j^l = q^\top u_j^l.$$

Because self-attention makes the output of a selected token depend on the other selected tokens, the routing also decides which tokens are made available to attend to: a token routed around a block is unchanged by it, and later tokens cannot attend to its updated representation. Since exactly $C$ tokens are selected per block, the computation graph and the tensor sizes are static: the total compute of a forward pass is fixed in advance and smaller than that of a vanilla transformer, while which tokens take the block is dynamic and context-sensitive. The source applies the rule to both the self-attention and the MLP of a block, not to a feed-forward layer alone, and deploys it on every other block.

> [!notation]
> - $u_j^l$ — the representation of token $j$ entering block $l$: the input the router scores and the residual path carries.
> - $s_j^l$ — the router score of token $j$ at block $l$: the linear projection $q^\top u_j^l$.
> - $q$ — the weight vector of the router's linear projection.
> - $N$ — the number of tokens of the sequence at a block.
> - $C$ — the capacity of a block: the number of tokens, less than $N$, that take its computation.
> - $\beta$ — the percentile $1 - C/N$ at which the block draws its threshold among the router scores.
> - $P_\beta$ — the $\beta$-th percentile: $P_\beta(\mathcal{Q}^l)$ is the $\beta$-th percentile of the set $\mathcal{Q}^l$ of the router scores of the sequence at block $l$.
> - $\mathcal{Q}^l$ — the set of the router scores of the sequence at block $l$.
> - $\mathcal{U}^l$ — the set of the $C$ tokens of block $l$ whose router score is above the threshold.
> - $\mathrm{B}$ — the computation of a block: its self-attention and the subsequent MLP.

```quote
Suppose $P_{\beta}(R^{l})$ is the $\beta$-th percentile of the set of router weights $R^{l}$, where $\beta=1-C/S$ and $C$ is the user-defined capacity per batch element (an integer $<S$ that defines the number of tokens from a sequence that will be processed by a given function). A block's output for a given token is: [...] Here, $\tilde{X}^{l}$ is the set of tokens whose router values $r_{i}^{l}>P_{\beta}(R^{l})$ (that is, the "top-k" tokens), and $f$ comprises self-attention and the subsequent MLP. [...] The cardinality of $\tilde{X}^{l}$ is $C$ (or $k$): the user-defined capacity.
```

## Remarks

- The source names the scheme expert choice: the tokens are the ones chosen, not the experts, and the top-$C$ selection by score keeps the number of computed tokens per block at exactly $C$; the source gives three reasons for it: no auxiliary balancing loss is needed, the relative magnitudes of the scores let the router rank which tokens most need the block, and one top-$k$ operation splits the tokens of the two mutually exclusive paths (Section 3.3). This is why `routing` names [[Expert choice routing]], and `load-balancing` is `other`: the family's properties count experts per token, and here one computation is chosen or skipped, with the load kept even by the fixed capacity rather than by any rule over experts.
- The router score is multiplied by the block output only for the tokens that take the block, which puts the router weights on the gradient path and trains them through the language modelling objective; the source reports that versions that also scaled the bypassed tokens were tried, and that scaling only the routed tokens seemed sufficient and was "implementationally simpler" (Section 3.4).
- The top-$C$ operation is not causal: whether a token's score is among the top $C$ depends on the scores of the tokens after it, which autoregressive sampling does not have. The source trains with the top-$k$ rule and samples with either a binary cross-entropy auxiliary loss on the router outputs, which it reports affects the language modelling objective by about 0.2–0.3% but allows autoregressive sampling, or a small auxiliary MLP predictor of whether the token is among the top $k$, which it reports does not affect the objective and is upwards of 97% accurate soon into training (Sections 3.5 and 4.2).
- In the source's experiments the capacity is 12.5% of the sequence, a top-$k$ of 256 of the 2048 tokens, and the rule is applied to every other block; reducing the capacity below 12.5% degraded performance, and stochastic routing, a top-$k$ over router weights drawn from a Gaussian, performed drastically worse than both the baseline and the normal MoD transformer (Sections 4.1 and 4.2). The source also combines the rule with mixture-of-experts layers, in a staged form before self-attention or an integrated form that adds "no-op" experts among the MLP experts, and reports the integrated form distinctly better than reducing expert capacity with token dropping (Section 4.3).
- The source writes the token embeddings as `X^{l}`, the token representation as `x_{i}^{l}`, the router score as `r_{i}^{l}`, the router weight vector as `w_{\theta}`, the set of router weights as `R^{l}`, the block function as `f_{i}` in Equation (1) and `f` in the text, the selected token set as `\tilde{X}^{l}` and the percentile as `P_{\beta}`. This note writes the router weight vector $q$, the block computation $\mathrm{B}$, the number of tokens $N$ and the sets $\mathcal{Q}^l$ and $\mathcal{U}^l$: the wiki's $x$ is its input, $w$ a weight vector of a unit, $f$ its model, $S$ its training sample and $R$ its risk, so each of these needs another symbol here.