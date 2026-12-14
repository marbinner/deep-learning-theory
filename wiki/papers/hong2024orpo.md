---
type: paper
title: "ORPO: Monolithic Preference Optimization without Reference Model"
authors: ["Jiwoo Hong", "Noah Lee", "James Thorne"]
year: 2024
venue: "Proceedings of the 2024 Conference on Empirical Methods in Natural Language Processing (EMNLP 2024)"
arxiv: "2403.07691"
summary: "Introduces odds ratio preference optimization: preference alignment in one stage, by adding to the negative log-likelihood a logistic loss on the log odds ratio of the two responses of a pair, with no reference model."
review: draft
---

## What it shows

- Introduces [[ORPO]], a reference-model-free monolithic preference alignment algorithm: it trains on pairs of responses to one prompt with the negative log-likelihood loss of the favored response plus a weighted logistic loss on the log odds ratio of the odds of generating the favored and the disfavored response, so that no separate supervised fine-tuning warm-up and no reference model are needed (Section 4.2, Eqs. (6) and (7); the absence of a warm-up stage and of a reference model is from the Introduction and the abstract).
- Studies the role of supervised fine-tuning in preference alignment, and reports that when a model is fine-tuned on chosen responses only, the log probabilities of chosen and rejected responses rise together, so that a rejected response can reach a comparable likelihood (Section 3, Figure 3, an OPT-350M pilot on HH-RLHF).
- Derives the gradient of the odds ratio loss as a weight times a weighted contrast of the two gradients of the log probability, the weight going to zero as the odds of the favored response grow relative to those of the disfavored one, and reads the factor one minus the probability of a response, in the denominators, as amplifying the gradient where the likelihood of a response is low (Section 4.3, Eqs. (8) to (10); Appendix A).
- Argues that the odds ratio is a better contrast than the probability ratio for aligning during supervised fine-tuning, because the log probability ratio has the sharper distribution of the two and so asks for a more extreme margin, which the source says leads to overly suppressing the logits of the tokens of the disfavored responses (Section 7.1, Figure 6; the ablation of Appendix B).
- Reports that fine-tuning Phi-2 (2.7B), Llama-2 (7B) and Mistral (7B) with ORPO on [[UltraFeedback]] alone reaches 87.92% and 91.41% on AlpacaEval 1.0 and 11.33% and 12.20% on AlpacaEval 2.0, and 7.23 and 7.32 in MT-Bench, for its two Mistral checkpoints (Section 6.1, Table 1; Section 6.2).
- Reports, judged by a reward model fitted to preferences on each dataset, the win rates of ORPO against supervised fine-tuning, PPO and DPO on OPT models from 125M to 1.3B: ORPO is preferred over SFT and PPO at every size, up to 80.5% and 85.8% on UltraFeedback, and its win rate over DPO rises with the size of the model (Section 6.3, Tables 2 and 3).
- Reports that ORPO needs no reference model and so updates the supervised fine-tuning model itself, which halves the number of forward passes per batch against RLHF and DPO (Section 7.3).

## Limits

The theory is the gradient of the odds ratio loss and its reading; the argument that the odds ratio is the better contrast of the two rests on a simulation of two uniform random variables (Figure 6) and on an ablation of the two on log probabilities, not on a result about the trained model. The comparisons are on OPT models from 125M to 1.3B, and on Phi-2 (2.7B), Llama-2 (7B) and Mistral (7B), against supervised fine-tuning, PPO and DPO; the source says it did not include a wider range of preference alignment algorithms and leaves scaling beyond 7B to future work (Limitations). The AlpacaEval and MT-Bench scores are judged by GPT-4 models, and the win rates by an OPT reward model trained on the same data. The source states no convergence result and no guarantee for the trained model.
