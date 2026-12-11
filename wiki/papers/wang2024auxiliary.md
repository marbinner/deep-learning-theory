---
type: paper
title: "Auxiliary-Loss-Free Load Balancing Strategy for Mixture-of-Experts"
authors: [Lean Wang, Huazuo Gao, Chenggang Zhao, Xu Sun, Damai Dai]
year: 2024
venue: "arXiv preprint, arXiv:2408.15664"
arxiv: "2408.15664"
summary: "Proposes Loss-Free Balancing, which balances the load of the experts of a mixture-of-experts layer with a per-expert bias on the router scores for the top-K choice only, so that no auxiliary loss and no interference gradient is used."
review: draft
---

## What it shows

- Proposes [[Auxiliary-loss-free load balancing]] (Section 3, Algorithm 1): a per-expert bias is added to the routing scores only to decide which experts enter the top-K selection (Eq. 3), while the gating value that weights the experts' outputs stays the unbiased score. After each batch the bias is moved by the update rate times the sign of its expert's load violation error, the average count of assigned tokens over the batch minus that expert's count, both computed on the previous batch.
- Reports that the rule produces no interference gradient on the language-modeling objective, unlike auxiliary-loss-controlled balancing, which faces a dilemma between load balance and model performance: a small auxiliary-loss coefficient causes routing collapse and a large one degrades performance (Section 2.2, Figure 2).
- Reports, on DeepSeekMoE models of 1B and 3B total parameters trained on 100B and 200B tokens, that the rule achieves lower validation perplexity and much better global load balance than auxiliary-loss-controlled training with coefficient $0.001$ (Table 2): perplexity 9.50 against 9.56 at 1B and 7.92 against 7.97 at 3B, and maximal violation 0.04 against 0.72 and 0.52.
- Compares the rule with auxiliary-loss-controlled balancing and with expert choice on three properties — balanced expert load, interference gradients and future-token leakage — and reports the rule has all three good properties, where a strong auxiliary loss trades balance for performance and expert choice leaks information from future tokens (Table 1, Section 5.2).
- Reports that the sign update — the bias moved by the update rate times the sign of the load error — is kept over the proportional update by the load error itself, which slightly improves load balance but not performance (Table 3), and that additive biases beat multiplicative ones (Table 4); the update rate $0.001$ is the appropriate choice among those tried (Section 4.3, Figure 4).
- Reports that the rule is naturally compatible with expert parallelism: its batch-level balance improves as the computation batch grows, while that of the auxiliary-loss-controlled method stays approximately constant (Section 5.1).

## Limits

The evidence is empirical, on MoE language models up to 3B total parameters trained on up to 200B tokens; the main comparison is against auxiliary-loss-controlled training with coefficient $0.001$ on the DeepSeekMoE backbone (Sections 4.1 and 4.2). The paper proves no convergence or regret statement for the bias dynamics. The claim in the abstract that the rule "elevates the upper bound of model performance" is argued from the absence of interference gradients, and the experiments compare training configurations rather than measure such a bound. The update rate is tuned only at the 1B scale and inherited at the 3B scale (Section 4.1).
