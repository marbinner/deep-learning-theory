---
type: definition
kind: object
family: routing
summary: "A routing rule for a mixture-of-experts layer: a router scores the layer's experts and keeps the $k$ largest of those scores, so that $k$ experts act on each token and the rest are not computed."
axis: architecture
source: "[[shazeer2017outrageously]]"
locator: "Section 2.1, Equations (3)-(5); Section 3.1; Section 5.2; Appendix C.1"
routing: token-choice
top-k:
load-balancing:
shared-experts: no
review: draft
---

**Top-k gating** is the routing rule of a [[Mixture of experts layer|mixture-of-experts layer]] in which the router scores the layer's experts and keeps only the $k$ highest scores, so that exactly $k$ experts act on each token and the others are not computed. In a layer of $N$ experts $E_i$, each a [[Position-wise feed-forward network|feed-forward network]] with its own parameters, the router gives token $u$ the score $s(u)_i$ of expert $i$, and the rule keeps the $k$ largest of those scores,

$$\operatorname{KeepTopK}\bigl(\{s(u)_j \mid 1 \le j \le N\},\, k\bigr),$$

and the layer returns the weighted sum of the kept experts' outputs,

$$r(u) = \sum_{i=1}^{N} g_{i}(u)\, E_i(u),$$

where $g_i(u)$ is the weight the router gives expert $i$: $0$ for every expert the choice drops, and for each of the $k$ kept ones a weight the router fixes. What the rule fixes is the choice — $k$ experts per token, whichever router computes the scores — and so the computation per token, which grows with $k$ and not with $N$; it leaves the weights $g_i(u)$ to the router. The source adds tunable Gaussian noise to a linear score before the choice and takes the softmax over the kept scores, which is the [[Sparsely-gated mixture of experts]] layer, while [[Mixtral 8x7B]] takes the softmax over the top-2 logits of a linear gate. The rule keeps $k$ experts per token, a count the source uses in Section 3.1: "If the gating network chooses $k$ out of $n$ experts for each example". It sets $k=4$ in its ordinary layers, and $k=2$ at each level of its hierarchical ones, so that each example is still processed by exactly 4 experts (Appendix C.1); it states no rule for choosing $k$. The rule says nothing about keeping the load of the experts even, which the source answers with two auxiliary losses on the gate values ([[Sparsely-gated mixture of experts]]), and no expert of such a layer acts on every token.

> [!notation]
> - $N$ — the number of experts of the layer. The source writes `n`; this note writes $N$ because $n$ is the number of training examples in the wiki.
> - $E_i$ — the computation of expert $i$, a feed-forward network with its own parameters.
> - $u$ — the representation of one token that the router and the experts read; the source writes `x`.
> - $s(u)$ — the vector of the router scores of the $N$ experts for the token $u$, before the top-$k$ choice. The source writes `H(x)`.
> - $g_i(u)$ — the weight the router gives expert $i$ for the token $u$: $0$ for every expert the choice drops, and a positive weight for each of the $k$ kept ones, whose value the router fixes. The source's `G(x)_i` is such a weight, the softmax over its kept scores.
> - $r(u)$ — the output of the layer on the token $u$. The source writes `y`.
> - $\operatorname{KeepTopK}$ — the operator that keeps the $k$ largest entries of a vector and sets the rest to $-\infty$, as in [[Sparsely-gated mixture of experts]].

```quote
We add two components to the Softmax gating network: sparsity and noise. Before taking the softmax function, we add tunable Gaussian noise, then keep only the top k values, setting the rest to $-\infty$ (which causes the corresponding gate values to equal $0$). The sparsity serves to save computation, as described above. [...] The amount of noise per component is controlled by a second trainable weight matrix $W_{noise}$.

$$G(x)=Softmax(KeepTopK(H(x),k))$$

$$H(x)_{i}=(x\cdot W_{g})_{i}+StandardNormal()\cdot Softplus((x\cdot W_{noise})_{i})$$

$$KeepTopK(v,k)_{i}=\begin{cases}v_{i}&\text{if $v_{i}$ is in the top $k$ elements of $v$.}\\ -\infty&\text{otherwise.}\end{cases}$$
```

## Remarks

- **The rule and the router it was written with.** The source introduces top-$k$ gating as "Noisy Top-K Gating", with the noise of Equation (4) and the softmax over the kept scores of Equation (3); this note states the choice that both share and leaves the router open, because the layers that use top-$k$ gating today do not add the noise, and so leaves the weights $g_i(u)$ to the router rather than fixing them. The `quote` above is Equations (3) to (5) of Section 2.1, with the paragraph that states them; the equation numbers are the source's.
- **Where the rule does not fix the router.** [[Sparsely-gated mixture of experts]] is this choice with a noisy router and the two balancing losses of Section 4; [[Mixtral 8x7B]] takes the softmax over the top-2 logits of a linear layer and adds no noise; [[Switch routing]] is the case $k=1$; [[BASE layers]] balances by construction; [[Hash routing]] replaces the router by a hash fixed before training. The wiki holds no entry for the plain top-$k$ choice with a learned router of its own, which is what this note states.
- **Why the properties are as they are.** `routing: token-choice` because the token's own router score decides which experts it reaches, as against [[Expert choice routing]], where the experts choose the tokens. `shared-experts: no` because no expert of the layer sees every token: the source's layer sums the gate values of the $k$ kept experts only (Equation 1). `top-k` is left empty because the rule fixes no value of $k$ and the source states no rule for choosing it: it sets $k=4$ for its ordinary language-modeling layers and $k=2$ at each level of its hierarchical ones, so that each example is still processed by exactly 4 experts (Appendix C.1), and the models that use the rule set their own. `load-balancing` is left empty because the rule says nothing about it: the source adds the importance and load losses of Section 4 on top of it, and later layers balance by a bias ([[Auxiliary-loss-free load balancing]]) or by construction ([[BASE layers]]), so the property belongs to those layers and not to the choice.
- **The computation per token.** An expert whose weight is $0$ need not be computed, so the layer costs $k$ experts per token however many it holds, and the parameter count grows with $N$ while the computation does not (Section 2). The source states this saving as the reason for the sparsity — "we have up to thousands of experts, but only need to evaluate a handful of them for every example" (Section 2) — and its largest models reach 131072 experts, up to 137 billion parameters in the MoE layer (Section 5.2).
- **What the sparsity costs.** The top-$k$ choice is not differentiable in the scores of the unkept experts, and the source notes that this "creates some theoretically scary discontinuities in the output of gating function", which it has not observed to be a problem in practice (Section 2.1). With $k > 1$ the gate values of the kept experts have nonzero derivatives with respect to the router's weights, and the router is trained by back-propagation with the rest of the model (Section 2.1).
- **In the source's notation.** The source writes the number of experts `n`, the token `x`, the router scores `H(x)` and the layer output `y`; this note writes $N$, $u$, $s(u)$ and $r(u)$, for the reasons given in [[Sparsely-gated mixture of experts]]. Its gate `G(x)_i` is the softmax over its kept scores, a weight and not a score, so this note does not give it a symbol of its own: it writes the weight the router supplies $g_i(u)$ and leaves its value to the router. Its `Softmax`, `Softplus`, `StandardNormal()` and `KeepTopK` are the source's own spellings; the last keeps its word here. Its $W_g$ and $W_{noise}$ belong to the noisy router, which this note does not state, and are declared there.