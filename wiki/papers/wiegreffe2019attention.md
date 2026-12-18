---
type: paper
title: "Attention is not not Explanation"
authors: [Sarah Wiegreffe, Yuval Pinter]
year: 2019
venue: "Proceedings of the 2019 Conference on Empirical Methods in Natural Language Processing and the 9th International Joint Conference on Natural Language Processing (EMNLP 2019)"
arxiv: "1908.04626"
doi: 10.18653/v1/D19-1002
summary: "Challenges the assumptions of the claim that attention is not an explanation, and finds that adversarial attention distributions, even when they can be trained, fail a diagnostic test that the trained attention passes."
review: draft
---

## What it shows

- Re-examines [[jain2019attention]] and argues its counterfactual experiments do not settle the question, for two reasons: the attention distribution is not a primitive — detaching it from the parameters that compute it "degrades the model itself" and removes the linkage that motivates the explainability claim — and existence of an alternative explanation does not entail that the original is not an explanation (Section 2.1).
- Introduces controlled tests on the binary-classification subset of the [[jain2019attention]] datasets with the same single-layer BiLSTM + additive attention setup: a uniform-weights model variant (attention frozen to uniform over the hidden states), a variance calibration over random-seed runs, a diagnostic framework that trains an MLP on frozen attention weights of the pretrained model, and an end-to-end adversarial training protocol (Sections 3.1, 3.2, 3.3, 3.4, 4).
- The uniform-weights model matches the attention model on three of the six tasks it first runs; on AG News and 20 Newsgroups the attention layer offers little or no improvement, so the paper concludes that these two datasets are not useful test cases for the debated question and sets them aside, keeping SST as borderline (Section 3.2, Table 2).
- Trains a model-consistent adversary — a full model trained with a loss trading prediction distance (total variation) against attention divergence (KL) — which reaches instance-average [[Jensen-Shannon divergence (definition)|Jensen–Shannon divergence]] above 0.4 at F1 on par with the base model (Table 4); the per-instance setup of [[jain2019attention]] sits "well below the curve" of the trained adversary's TVD/JSD plot (Figure 5), an exaggeration of how manipulable attention is (Section 4).
- Feeding the adversarially trained attention distributions into the diagnostic MLP of Section 3.4 shows they are "usually completely incapable" of providing useful non-contextual guides, which the authors read as evidence that the adversarial distributions "deprive the underlying model from some form of understanding it gained over the data" (Sections 3.4, 4).
- Argues the answer depends on the definition of explanation: under transparency or interpretability as the standard, the exclusivity requisite of [[jain2019attention]] is well-defined and adversarial distributions matter; under plausible-rationale explainability they do not (Section 5, 6).

## Limits

- The experiments reproduce the binary-classification subset of [[jain2019attention]] with LSTM models only; the paper leaves question answering, seq2seq models, other languages and human evaluation to future work (Sections 3.1, 6).
- The uniform-weights result is presented as a baseline argument, not a claim that attention is useless: on the three tasks where the uniform model matches the attention model the attention layer offers little improvement, but on the remaining tasks (Diabetes above all, where the uniform model loses several F1 points) attention matters, and the paper does not test whether attention helps on tasks where it is necessary in the first place.
- The diagnostic MLP is a proxy measure: the paper itself calls its methods "functionally-grounded evaluation ... without human evaluation" (Section 5).
- A preliminary version of the theoretical argument was published as a blog post, and the arXiv v3 was updated after an online discussion (footnote 1).