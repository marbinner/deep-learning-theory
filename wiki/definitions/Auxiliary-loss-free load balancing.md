---
type: definition
kind: procedure
family: routing
summary: "A load-balancing rule for top-K mixture-of-experts routing: a per-expert bias enters the router scores only for the top-K choice, and moves by a fixed step after every batch with that expert's load error."
axis: architecture
source: "[[wang2024auxiliary]]"
locator: "Section 3, Equation (3), Algorithm 1"
routing: token-choice
load-balancing: bias-adjustment
review: draft
---

**Auxiliary-loss-free load balancing** (Loss-Free Balancing) is a rule for balancing the load of the experts of a top-K mixture-of-experts layer, such as [[Sparsely-gated mixture of experts]], without any auxiliary loss. It keeps a bias $c_i$ for every expert $i$ and adds it to the router score $s_{i,t}$ of token $t$ only to decide which $M$ experts of that token are selected:

$$g_{i,t} = \begin{cases} s_{i,t}, & s_{i,t} + c_i \in \operatorname{Topk}\left(\{s_{j,t} + c_j \mid 1 \leq j \leq N\}, M\right), \\ 0, & \text{otherwise}, \end{cases}$$

so the selection is made on the biased scores, while the gating value $g_{i,t}$ that weights the output of expert $i$ is still the unbiased score $s_{i,t}$: the bias never enters the gradient of the model output. After every batch the bias is moved by a fixed step $\gamma$ in the direction of the load error $e_i$ of its expert, which is the average count of assigned tokens over the batch minus that expert's count, both computed on the previous batch:

$$c_i \leftarrow c_i + \gamma \cdot \operatorname{sign}(e_i),$$

initialized at $c_i = 0$, so that an overloaded expert's bias falls and an underloaded one's rises until the load is balanced. Because no term of the loss carries the bias, the rule adds no gradient of its own to the training objective, unlike auxiliary-loss-controlled balancing; DeepSeek-V3 adopts it for its mixture-of-experts layers and calls the step $\gamma$ the bias update speed.

> [!notation]
> - $N$ — the number of experts of the layer.
> - $M$ — the number of experts to which each token is routed; the source writes `K`.
> - $s_{i,t}$ — the router score (affinity) of expert $i$ for token $t$, before the bias.
> - $g_{i,t}$ — the gating value that weights the output of expert $i$ for token $t$.
> - $c_i$ — the bias of expert $i$, added to the router scores for the top-K choice only; the source writes `b_{i}`.
> - $\gamma$ — the bias update step after each batch; the source writes `u`.
> - $e_i$ — the load error of expert $i$: the average number of assigned tokens over the batch minus the number assigned to expert $i$, computed on the previous batch.
> - $\operatorname{Topk}$ — the operator that keeps the $M$ largest scores of its argument.
> - $\operatorname{sign}$ — the sign function: $1$ for a positive argument, $-1$ for a negative one, $0$ for zero.

```quote
For a better load-balancing alternative that does not directly interfere with the main gradients from the training objective, we propose Loss-Free Balancing, which directly adjusts the gating scores of each expert according to their balance condition. [...] Note that the expert bias term $b_{i}$ is only used to adjust the routing strategy by influencing the top-K selection. It is not added to the $g_{i,t}$ that weights the output of the selected experts when computing the final output of the MoE layer. [...] To be specific, for each ${b}_{i}$, we keep monitoring its corresponding expert load on the previous batch. If an expert has a heavy load on the previous batch, we will reduce its bias. Otherwise, we will increase it. [...] It is worth noting that we update the biases based on the historical balance condition, since utilizing the load information of the current sequence will break the causal constraint of language modeling, leading to leakage of the information of future tokens.
```

## Remarks

- The rule changes only which experts are selected, not how they are weighted: the source states that the bias is "only used to adjust the routing strategy by influencing the top-K selection" and is not added to the gating values. The paper says the update uses the load of the previous batch because using the load of the current sequence would break the causal constraint of language modeling and leak information from future tokens.
- DeepSeek-V3 uses the same rule with the bias updated once per training step from the load on the whole batch of that step, and keeps a complementary sequence-wise balance loss with a small coefficient to prevent extreme imbalance within a single sequence; its bias update speed is $0.001$ for the first 14.3T training tokens and $0.0$ for the remaining 500B ([[deepseek2024v3]]). The wiki's entry for the model is planned, not written.
- The paper compares the rule with auxiliary-loss-controlled balancing and with expert choice: it reports balanced load, no interference gradients and no future-token leakage, where a strong auxiliary loss trades balance for performance and expert choice balances by letting later tokens choose (Table 1).
- The source writes the number of experts as `N` and the routing count as `K`; this note writes the count $M$, because `K` is the kernel in the wiki's notation, and the bias $c_i$ and the update step $\gamma$, because `b` is the layer bias throughout the wiki and the paper's own `u` collides with the update map of [[Modern Hopfield update]]. The source's scores $s_{i,t}$, gating values $g_{i,t}$ and errors $e_i$ keep their letters.
