---
type: definition
kind: object
family: routing
summary: "Experts of a mixture-of-experts layer that every token uses in addition to the routed ones, without going through the router, so that the routed experts can specialise."
axis: architecture
source: "[[dai2024deepseekmoe]]"
locator: "Section 3.2, Eqs. (9)-(11)"
routing:
top-k:
load-balancing:
shared-experts: yes
review: draft
---

**Shared experts** are the experts of a [[Mixture of experts layer|mixture-of-experts layer]] that every token uses in addition to the experts that the router selects. They take no gate value from the router: their outputs enter the layer's sum unweighted, and the remaining experts are routed among them by the usual top-$k$ rule. The construction is that of [[DeepSeekMoE]], which calls it shared expert isolation and keeps $c$ shared experts of a layer that holds $qN$ experts in all: for the hidden state $u_\tau^{(l)}$ of token $\tau$ after the attention of block $l$, the layer computes

$$h_\tau^{(l)} = \sum_{i=1}^{c} E_i\bigl(u_\tau^{(l)}\bigr) + \sum_{i=c+1}^{qN} g_{i,\tau}\, E_i\bigl(u_\tau^{(l)}\bigr) + u_\tau^{(l)},$$

with the gate values $g_{i,\tau}$ nonzero only on the $qk - c$ routed experts whose scores $s_{i,\tau}$ are the largest among the $qN - c$ routed ones; the first sum has no gate, so the shared experts act on every token regardless of the router, and the count $qk - c$ keeps the computation per token at what it is without shared experts. The source states the purpose as capturing and consolidating common knowledge across contexts, so that the routed experts do not redundantly re-learn it and can specialise.

> [!notation]
> - $c$ — the number of shared experts of the layer. The source writes `K_s`.
> - $qN$ — the number of experts of the layer in all, shared and routed.
> - $u_\tau^{(l)}$ — the hidden state of token $\tau$ after the attention module of block $l$.
> - $h_\tau^{(l)}$ — the output hidden state of token $\tau$ after block $l$.
> - $\tau$ — the position of a token in the sequence.
> - $E_i$ — the computation of expert $i$, a feed-forward network with its own parameters.
> - $g_{i,\tau}$ — the gate value that weights the output of expert $i$ for token $\tau$; it is $0$ for the shared experts, whose outputs enter unweighted.
> - $s_{i,\tau}$ — the router score (affinity) of expert $i$ for token $\tau$.

```quote
Towards this objective, in addition to the fine-grained expert segmentation strategy, we further isolate $K_{s}$ experts to serve as shared experts. Regardless of the router module, each token will be deterministically assigned to these shared experts. In order to maintain a constant computational cost, the number of activated experts among the other routed experts will be decreased by $K_{s}$, as depicted in Figure 2(c).
```

## Remarks

- The property `shared-experts: yes` records that the routing rules of this family may keep experts that see every token; it names no number. The number is a property of a layer or of a model, recorded on its own entry: [[DeepSeekMoE]] keeps 1, 2 and 4 shared experts at its 2B, 16B and 145B sizes (Sections 4.2, 5.1.2, 7.1), and the mixture-of-experts models of the catalogue record theirs from their technical reports and configurations.
- The source keeps the shared experts' outputs unweighted, with no gate and no normalizing factor, and reduces the number of routed experts a token reaches by the number of shared ones to keep the computation per token constant (Section 3.2, Eqs. (9)-(11)). In the formula above the shared experts sit in the positions $1$ to $c$ of the layer's experts, as in the source's Eq. (9); the router scores the only remaining $qN - c$ routed experts, Eq. (10).
- The source credits the prototype of shared expert isolation to the Residual-MoE of DeepSpeed-MoE ([[rajbhandari2022deepspeed]]), in which every token passes one fixed dense MLP module and one routed expert whose outputs are added, and contrasts its engineering origin with the algorithmic standpoint of [[DeepSeekMoE]] (Section 3.2). In Residual-MoE the fixed module is a dense feed-forward network rather than one of the layer's experts; the routing family holds no entry for it.
- The evidence on why they work is empirical, from the papers that keep them: in the ablation of [[dai2024deepseekmoe]], isolating one expert as the shared one on top of GShard improves the performance across a majority of benchmarks at equal total and activated parameters (Section 4.4), and disabling the shared expert of DeepSeekMoE 2B and activating one more routed expert in its place raises the Pile loss from 1.808 to 2.414 at the same computational cost (Section 4.5), which the source reads as the shared expert capturing fundamental knowledge that the routed experts do not hold.
- `routing`, `top-k` and `load-balancing` are left empty: they describe a routing rule of its own, and shared experts are a part of a layer that can stand under several of them, so the number of activated routed experts, the router and the balancing belong to the entries of [[DeepSeekMoE]] and of the mixture-of-experts models that keep shared experts, not to this one.
- The note writes the number of shared experts $c$ for what the source writes `K_s`, because $K$ is a kernel in this wiki, and the token position $\tau$ for what the source writes `t`, because $t$ is training time, as in [[DeepSeekMoE]].
