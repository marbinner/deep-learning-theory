---
type: definition
kind: object
family: routing
summary: A mixture-of-experts architecture that splits each expert into smaller fine-grained experts and keeps some experts shared by every token, so that the routed experts specialise.
axis: architecture
source: "[[dai2024deepseekmoe]]"
locator: "Section 3.1, Eqs. (6)–(8); Section 3.2, Eqs. (9)–(11)"
variant-of: "[[Sparsely-gated mixture of experts]]"
routing: token-choice
top-k:
load-balancing: auxiliary-loss
shared-experts: yes
review: draft
---

**DeepSeekMoE** is a mixture-of-experts architecture whose layers replace the feed-forward network of a transformer block with experts, each a [[Position-wise feed-forward network|feed-forward network]], and change the conventional top-$k$ routing in two ways. Fine-grained expert segmentation splits each of the $N$ experts into $q$ smaller experts of $1/q$ its intermediate width, so that the layer has $qN$ experts, and sends each token to $qk$ of them rather than the $k$ of the conventional layer. Shared expert isolation reserves $c$ of the $qN$ experts as shared experts that act on every token regardless of the router, and reduces the routed experts that a token reaches to $qk - c$, so that the computation is unchanged. The layer computes

$$z_\tau^{(l)} = \sum_{i=1}^{c} \mathrm{FFN}_i\bigl(u_\tau^{(l)}\bigr) + \sum_{i=c+1}^{qN} g_{i,\tau}\,\mathrm{FFN}_i\bigl(u_\tau^{(l)}\bigr) + u_\tau^{(l)},$$

$$g_{i,\tau} = \begin{cases} s_{i,\tau}, & s_{i,\tau} \in \operatorname{Topk}\bigl(\{s_{j,\tau} : c + 1 \le j \le qN\},\, qk - c\bigr), \\ 0, & \text{otherwise}, \end{cases} \qquad s_{i,\tau} = \operatorname{softmax}_i\bigl(u_\tau^{(l)\top} e_i^{(l)}\bigr),$$

where $u_\tau^{(l)}$ is the hidden state of token $\tau$ after the attention module of block $l$, $\mathrm{FFN}_i$ is the feed-forward network of expert $i$, $g_{i,\tau}$ is its gate for token $\tau$, $s_{i,\tau}$ is the affinity of token $\tau$ to expert $i$, and $e_i^{(l)}$ is the centroid of expert $i$ in block $l$.

> [!notation]
> - $u_\tau^{(l)}$ — the hidden state of token $\tau$ after the attention module of block $l$, which the mixture-of-experts layer acts on.
> - $z_\tau^{(l)}$ — the output hidden state of token $\tau$ after block $l$.
> - $\tau$ — the position of a token in the sequence. The source writes `t`, which this wiki uses for training time.
> - $N$ — the number of experts of the layer before fine-grained segmentation.
> - $q$ — the segmentation factor: each expert is split into $q$ smaller experts, each with $1/q$ of its intermediate width. The source writes `m`.
> - $c$ — the number of shared experts. The source writes `K_s`.
> - $g_{i,\tau}$ — the gate value of expert $i$ for token $\tau$.
> - $s_{i,\tau}$ — the token-to-expert affinity of expert $i$ for token $\tau$.
> - $e_i^{(l)}$ — the centroid of expert $i$ in block $l$.
> - $\operatorname{Topk}$ — the set of the largest scores among the scores it is given, as many as its second argument asks for.

```quote
To be specific, on top of a typical MoE architecture shown in Figure 2(a), we segment each expert FFN into $m$ smaller experts by reducing the FFN intermediate hidden dimension to $\frac{1}{m}$ times its original size. Since each expert becomes smaller, in response, we also increase the number of activated experts to $m$ times to keep the same computation cost, as illustrated in Figure 2(b). [...] Towards this objective, in addition to the fine-grained expert segmentation strategy, we further isolate $K_{s}$ experts to serve as shared experts. Regardless of the router module, each token will be deterministically assigned to these shared experts. In order to maintain a constant computational cost, the number of activated experts among the other routed experts will be decreased by $K_{s}$, as depicted in Figure 2(c).
```

## Remarks

- Its layers replace the feed-forward network of a [[Transformers|transformer]] block; at 16B the paper substitutes all feed-forward networks except the first, because it observes that the load balance of the first layer converges especially slowly, and at 145B it does the same (Section 5.1.2, Section 7.1).
- The router is the softmax over the experts of the inner product of the token state with an expert centroid, as in the conventional mixture of experts that the paper takes as its starting point (Section 2, Eqs. (3)–(5); Section 3.2, Eq. (11)).
- The paper defines an expert-level balance loss and a device-level balance loss (Section 3.3). The 2B and 16B models are trained with the expert-level loss only, because all experts of a layer sit on one device and the paper does not employ the device-level loss (Section 4.1.3, Section 5.1.2); the 145B model, whose routed experts are spread over four devices, uses both (Section 7.1).
- At 2B the layer uses 1 shared expert and 63 routed experts of which 7 are activated, at 16B 2 shared and 64 routed of which 6 are activated, and at 145B 4 shared and 128 routed of which 12 are activated, so the number of experts that act on a token is not one number for the architecture (Section 4.2, Section 5.1.2, Section 7.1, Table 7).
- The note writes the segmentation factor $q$ for what the source writes `m`, because $m$ is the width in this wiki, the number of shared experts $c$ for what the source writes `K_s`, because $K$ is a kernel in this wiki, and the token position $\tau$ for what the source writes `t`, because $t$ is training time.
