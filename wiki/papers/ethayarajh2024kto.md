---
type: paper
title: "KTO: Model Alignment as Prospect Theoretic Optimization"
authors: ["Kawin Ethayarajh", "Winnie Xu", "Niklas Muennighoff", "Dan Jurafsky", "Douwe Kiela"]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024)"
arxiv: "2402.01306"
summary: "Derives an alignment loss, Kahneman-Tversky optimization, from the Kahneman-Tversky value function of prospect theory, and reports it matches preference-based alignment from 1B to 30B parameters on binary labels."
review: draft
---

## What it shows

- A family of loss functions for aligning language models with human feedback, called human-aware losses (HALOs), in which the loss is a value function of an implied reward less a reference point; DPO and PPO-Clip are shown to be HALOs (Definition 3.4, Theorem 3.5, Appendix B).
- Kahneman-Tversky optimization (KTO), a HALO built from the Kahneman-Tversky value function with the logistic function in place of its power function, the KL divergence between the policy and the reference model as the reference point, and separate weights for desirable and undesirable outputs; it is trained on a dataset of outputs each labelled desirable or undesirable (Section 4.1, Equation 8).
- In the experiments the reference point is estimated from mismatched pairs within a microbatch, and the estimate is not backpropagated through (Section 4.1).
- With models from 1B to 30B parameters, SFT+KTO is competitive with SFT+DPO as judged by GPT-4-0613 against the SFT targets, and KTO alone is better than DPO alone for the Llama models (Section 4.3, Figure 3).
- On Zephyr-β-SFT aligned on [[UltraFeedback]] for one epoch, KTO scores 58.6 on MMLU, 53.5 on GSM8K, 30.9 on HumanEval and 52.6 on BBH, against 58.2, 40.0, 30.1 and 44.1 for DPO; using one output per input still beats DPO (Section 4.3, Table 2).
- Up to 90% of the desirable examples can be discarded, with the weights adjusted to keep the effective ratio in a range the paper recommends, while the aligned Llama-7B model still matches or exceeds its DPO counterpart (Section 4.3, Figure 5).
- At sufficient scale KTO is competitive with its SFT+KTO counterpart without supervised finetuning first, which the paper reports for none of the other methods it tested (Section 4.3).
- The paper argues that preference likelihood alone does not identify the corresponding prospect-theoretic values (Theorem 4.2), and that under contradictory preferences the KTO update increases the relative likelihood of the majority-preferred output for a loss-neutral value function, where the optimal DPO policy assigns greater probability to the minority-preferred one in the worst case, when the majority preference is weak and the reference model is sufficiently unaligned (Theorem 4.3 and the paragraph after it).
- The contribution of an example to the KTO gradient tends to zero as its reference-adjusted implied reward tends to plus or minus infinity, given a bounded gradient of the log-probability (Proposition 4.1).

## Limits

The experiments align Pythia-{1.4B, 2.8B, 6.9B, 12B} and Llama-{7B, 13B, 30B} on Anthropic-HH, [[OpenAssistant Conversations]] and SHP, and the later ones use Mistral-7B derivatives, Zephyr-β-SFT and Llama-3 8B, so the reported comparisons are those of these model families and datasets (Sections 3.3 and 4.3). Most of the preference data is converted to binary feedback by treating the preferred output as desirable and the dispreferred one as undesirable, which the paper calls a naive assumption made for simplicity (Section 4.1). The paper's own conclusion is that no one HALO is universally superior and that the best loss depends on the setting (Section 6). The value function is taken from experiments on monetary gambles, and the paper says that it is almost certainly not how humans perceive the relative goodness of text (Section 5).
