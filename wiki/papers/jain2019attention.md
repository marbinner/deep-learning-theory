---
type: paper
title: "Attention is not Explanation"
authors: [Sarthak Jain, Byron C. Wallace]
year: 2019
venue: "Proceedings of the 2019 Conference of the North American Chapter of the Association for Computational Linguistics: Human Language Technologies, Volume 1 (Long and Short Papers) (NAACL 2019)"
arxiv: "1902.10186"
doi: 10.18653/v1/N19-1357
summary: "Tests whether attention weights explain a prediction on BiLSTM attention over NLP tasks: the correlations with feature-importance measures are weak, and permuted or adversarial attention often leaves the prediction unchanged."
review: draft
---

## What it shows

- Sets up the two properties a faithful attention explanation should have: (i) attention weights correlate with feature-importance measures such as gradients, and (ii) alternative or counterfactual attention configurations yield corresponding changes in prediction, and otherwise are equally plausible as explanations (Section 1).
- Across a battery of English datasets — SST, IMDb, ADR tweets, 20 Newsgroups, AG News, the MIMIC discharge-summary tasks Diabetes and Anemia, CNN/DailyMail question answering, bAbI tasks 1–3 and SNLI — with BiLSTM, average (weighted-sum) and convolutional encoders and two attention scoring functions (additive and scaled dot-product), the rank correlation between attention weights and gradient-based or leave-one-out feature-importance scores is weak and inconsistent for the BiLSTM encoder: the central density of the per-instance correlations hovers around or below 0.5 in most corpora, significant on the long-document MIMIC and QA tasks but still weak (Section 4.1, Table 3). The correlation is Kendall's tau, the rank correlation over the tokens of each instance.
- Randomly permuting the attention weights of an instance while keeping the hidden states fixed often changes the prediction little even where the original attention was peaked: many instances have a large maximum attention weight and a small median change in output (Section 4.2.1).
- An adversarial search for attention distributions that maximize the [[Jensen-Shannon divergence (definition)|Jensen–Shannon divergence]] from the observed one subject to the [[Total variation distance|total variation distance]] of the output staying within a small threshold (0.01 for text classification, 0.05 for question answering) finds, for a significant number of examples, distributions nearly maximally different from the observed one that yield essentially the same output; the trend that peaked attention makes such adversaries harder to find is realized only weakly (Section 4.2.2).
- The paper reports much stronger correlations for the weighted-average encoder and hypothesizes that this is because BiLSTM hidden states potentially incorporate information from all words (Section 4.1).
- The paper's own summary: attention modules consistently improve predictive performance, but their ability to provide transparency or meaningful explanations is "at best, questionable — especially when a complex encoder is used" (Section 6).

## Limits

- The authors state their limitations themselves (Section 6): the alternative importance measures are not ground truth, and how strong a correlation should be to establish reliability is subjective; irrelevant features may depress the Kendall tau measure, though the stronger average encoder correlations argue against noise alone explaining the gap; only a handful of attention variants were tested; the counterfactual experiments show the existence of equivalent heatmaps, which does not by itself prove the model did not make the prediction in the attended way; and the tasks all have unstructured output spaces, so seq2seq tasks were not considered.
- The findings are for the models and datasets tested, predominantly BiLSTM encoders on English classification and QA; the paper reports that the weighted-average encoder behaves better with respect to both criteria, and that convolutional and average (non-recurrent) encoders are comparable for classification though markedly worse for QA tasks; it does not test transformer models.
- The adversarial and permutation experiments detach the attention weights from the parameters that computed them: the same model parameters are kept while the attention distribution is replaced, which [[wiegreffe2019attention]] argue changes what the experiment tests.