---
type: definition
kind: object
family: routing
summary: "Each token is sent to the k experts with the largest softmax router probability over the N experts, the gate of a kept expert being its probability renormalized over the k kept; k is the model's own, vacuously renormalized at k=1."
axis: architecture
source: "[[jiang2024mixtral]]"
locator: "Section 2.1, the gating formula"
routing: token-choice
top-k:
load-balancing:
shared-experts: no
review: draft
---

**Top-k softmax routing** is the token-choice routing rule of a [[Mixture of experts layer|mixture-of-experts layer]] in which the router's scores are the softmax probabilities over the layer's $N$ experts, the token is sent to the $k$ experts with the largest of them, and the gate of a kept expert is its probability renormalized over the $k$ kept ones. In a layer of $N$ experts $E_i$, each a [[Position-wise feed-forward network|feed-forward network]] with its own parameters, a linear router gives a token with state $u$ the logits $s(u)$, whose softmax over all $N$ experts is the probability vector

$$q(u)_i = \frac{\mathrm{e}^{s(u)_i}}{\sum_{j=1}^{N} \mathrm{e}^{s(u)_j}},$$

the token is sent to the $k$ experts with the largest probabilities, and the layer returns the weighted sum of the kept experts' outputs,

$$r(u) = \sum_{i=1}^{N} g_i(u)\, E_i(u), \qquad g_i(u) = \frac{q(u)_i}{\sum_{j \in \operatorname{TopK}(q(u))} q(u)_j} \ \text{ if } i \in \operatorname{TopK}(q(u)), \qquad g_i(u) = 0 \ \text{ otherwise},$$

where $\operatorname{TopK}$ keeps the $k$ largest entries of its argument. The rule names the choice — the $k$ experts of a token, whichever router computes the logits — and the weights of the chosen experts, the renormalized probabilities; it names no rule for choosing $k$, which each model sets for itself, [[Switch routing]] being the case $k=1$, where the renormalization of the single kept expert's probability is vacuous. The report that states it calls it a "simple and performant" implementation of the gating network among the alternatives, cites [[shazeer2017outrageously]], and sets $k=2$ in its [[Mixtral 8x7B]] layer, whose output is the sum of two gate-weighted [[SwiGLU]] blocks; the rule adds no noise to the logits, and the report names no balancing loss for it. As in [[Top-k gating]], an expert whose gate is $0$ is not computed, so the layer costs $k$ experts per token however many it holds.

> [!notation]
> - $N$ — the number of experts of the layer. The source writes `n`.
> - $E_i$ — the computation of expert $i$, a feed-forward network with its own parameters. The source writes `E_{i}(x)`.
> - $u$ — the representation of one token that the router and the experts read; the source writes `x`.
> - $s(u)$ — the vector of the router's logits for the token $u$, before the softmax: the source's `x\cdot W_{g}`.
> - $q(u)$ — the softmax of the logits over all $N$ experts: the router's probability for each expert. The wiki's $p$ is the number of trainable parameters, so the probability keeps another letter.
> - $g_i(u)$ — the gate of expert $i$ for the token $u$: its probability renormalized over the $k$ kept ones, and $0$ for every expert the choice drops. The source's `G(x)_i` is such a weight.
> - $r(u)$ — the output of the layer on the token $u$. The source writes `y`.
> - $\operatorname{TopK}$ — the operator that keeps the $k$ largest entries of its argument.
> - $\operatorname{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum, over all the entries the vector has.

```quote
There are multiple alternative ways of implementing $G(x)$ [6, 15, 35], but a simple and performant one is implemented by taking the softmax over the Top-K logits of a linear layer [28]. We use

$$G(x):=\text{Softmax}(\text{TopK}(x\cdot W_{g})),$$

where $(\text{TopK}(\ell))_{i}:=\ell_{i}$ if $\ell_{i}$ is among the top-K coordinates of logits $\ell\in\mathbb{R}^{n}$ and $(\text{TopK}(\ell))_{i}:=-\infty$ otherwise.
```

## Remarks

- **The choice and the weights.** The choice is the [[Top-k gating|top-k choice]] on the token side: the $k$ experts with the largest router scores, as against [[Expert choice routing]], where the experts choose the tokens. What fixes this rule is the weights: the probabilities are the softmax over all $N$ experts of the logits of a linear layer, and the gate of a kept expert is its probability renormalized over the $k$ kept ones, so the $k$ gates sum to one. The rule names no noise on the logits, which the [[Sparsely-gated mixture of experts]] router adds, and no balancing loss, which that entry adds on top of the choice; the report that states the rule names none.
- **Where the two spellings meet.** The source's formula keeps the $K$ largest logits and takes the softmax over them, which is the same weights: the softmax is shift-invariant, so setting the dropped logits to $-\infty$ before it and renormalizing the kept probabilities after it give the same $g_i(u)$. The [modeling code of the released weights](https://github.com/huggingface/transformers/blob/v4.36.0/src/transformers/models/mixtral/modeling_mixtral.py) spells it the second way — a softmax over all experts, then the top $k$ probabilities, divided by their sum. This note states the renormalization explicitly because it is what the released implementation does and because the two spellings agree; at $k=1$ the renormalized probability of the single kept expert equals its own probability, so [[Switch routing]] matches this rule.
- **`top-k` and `load-balancing` are left empty** because the rule fixes no value of $k$ and states no balancing: $k$ is a hyper-parameter of the model that uses the rule, and the source sets $K=2$ in its Mixtral layer (Section 2.1) and names no loss on the router. The source does note that expert parallelism "introduces challenges in load balancing" (Section 2.1), without answering it; the released configuration sets `router_aux_loss_coef` to 0.02, which the report does not discuss.
- **`shared-experts: no`** because the rule's layer sums the gates of the $k$ kept experts only, so no expert of it acts on every token; a model that keeps experts for every token on the side, as [[DeepSeekMoE]] does, states that separately.
- **The source's notation.** The source writes the number of experts `n`, the token `x`, the router weight `W_{g}` and the layer output `y`; this note writes $N$, $u$, keeps `W_{g}` as the source's product $u \cdot W_{\mathrm{g}}$ inside $s(u)$, and writes $r(u)$, for the reasons given in [[Sparsely-gated mixture of experts]]. Its `Softmax` and `TopK` are written $\operatorname{softmax}$ and $\operatorname{TopK}$; the `G(x)` of the source and its subscript $i$ are the gate $g_i(u)$ of this note, quoted as code and not as a formula, and its `K` is the count $k$, because $K$ is a kernel in the wiki.
- **The report gives no derivation and no theorem.** The rule is stated as the architecture of [[Mixtral 8x7B]], with the expert functions left open ("an expert is a standard feedforward block", and SwiGLU in the model); the quote above is the paragraph of Section 2.1 that states the gate, with its formula for `TopK`.
