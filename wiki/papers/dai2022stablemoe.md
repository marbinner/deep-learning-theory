---
type: paper
title: "StableMoE: Stable Routing Strategy for Mixture of Experts"
authors: [Damai Dai, Li Dong, Shuming Ma, Bo Zheng, Zhifang Sui, Baobao Chang, Furu Wei]
year: 2022
venue: "Proceedings of the 60th Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), ACL 2022"
arxiv: "2204.08396"
doi: "10.18653/v1/2022.acl-long.489"
summary: "Identifies the routing fluctuation problem — the target expert of the same input keeps changing during learning-to-route training — and fixes it by distilling the routing strategy into a lightweight router and freezing it."
review: draft
---

## What it shows

- The routing fluctuation problem: in learning-to-route MoE training the same input may be assigned to different experts along training, while only one expert is activated for it at inference; the paper measures that with BASE Layer, 40.9% of tokens have their last expert change after 20% of training steps and 15.4% after 80% of steps (Section 1, Figure 2).
- The mixture-of-experts layer for Transformers as a sparse gating of feed-forward experts added to the residual stream, Eq. (4): $\mathbf{h}_t^l = \sum_{i=1}^{N} g_i(\mathbf{h}_t^{l-1})\,\mathrm{FFN}_i(\mathbf{h}_t^{l-1}) + \mathbf{h}_t^{l-1}$ (Section 2).
- StableMoE: two training stages — first learn a balanced, cohesive routing strategy and distill it into a lightweight router decoupled from the backbone, then freeze that router for the rest of training (Section 3).
- Experiments on language modelling and multilingual machine translation: StableMoE outperforms existing MoE methods in convergence speed and performance (Abstract); freezing the distilled router lowers the validation perplexity of BASE Layer by 0.63, and disabling stage 2 costs StableMoE 0.20 perplexity (Section 4.4.2, Table 5).

## Limits

- The paper measures routing stability and perplexity on its own training runs; it proves no theorem about what the models represent.
- The routing fluctuation statistics are for BASE Layer on the paper's validation set, not for every routing rule (Section 1).
- The gains of the fixed routing strategy are ablations at the scales the paper ran (Section 4.4.2).

> [!notation]
> - $\mathbf{h}_t^l$ — the hidden state of the $t$-th token after the $l$-th layer, as the source's Eq. (4) uses it.
> - $N$ — the total number of experts of the mixture-of-experts layer, as the source's Eq. (4) defines it.
> - $g_i$ — the gating function of expert $i$: the sparse weight the layer gives the output of that expert for one token, as the source's Eq. (4) defines it.
> - $\mathrm{FFN}_i$ — the $i$-th expert of the layer: a feed-forward network, as the source's Eq. (4) defines it.