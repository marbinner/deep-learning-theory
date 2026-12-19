---
type: paper
title: "Learning to Deceive with Attention-Based Explanations"
authors: [Danish Pruthi, Mansi Gupta, Bhuwan Dhingra, Graham Neubig, Zachary C. Lipton]
year: 2020
venue: "Proceedings of the 58th Annual Meeting of the Association for Computational Linguistics (ACL 2020)"
arxiv: "1909.07913"
doi: 10.18653/v1/2020.acl-main.432
summary: "Trains models whose attention hides designated tokens they still rely on, at little cost in accuracy, and shows in a human study that the manipulated explanations deceive auditors of a gender-biased model."
review: draft
---

## What it shows

- Questions whether attention scores necessarily indicate the features that influence a model's predictions, and shows attention scores are easy to manipulate: a training scheme with an additive penalty on the log of one minus the attention mass on a pre-specified set of impermissible words that pushes that mass down (Sections 1, 3).
- Across classification models (including a BiLSTM and an embedding-based model) on occupation classification with gender-revealing tokens as the impermissible set, and sequence-to-sequence models on bigram flip, sequence copy, sequence reverse and English–German machine translation, the attention mass on impermissible tokens can be severely reduced while the original accuracy is preserved on most tasks; the paper names one exception, the SST task with distractor sentences, where the Embedding and BiLSTM models lose accuracy along with the attention mass (Table 3, Section 5.1). For example the BERT model on that same SST task reduces its maximum attention mass over the movie review from 96.2% to $10^{-3}$% while its accuracy stays over 90% (Table 3, Section 5.1).
- The manipulated models still rely on the impermissible features for prediction: the same model class trained with the impermissible tokens deleted or anonymized reaches lower accuracy — 93.8% against 96.4% on occupation classification — and the paper reads the gap as evidence that the manipulated models cannot keep their accuracy unless they rely on those tokens (Table 3, Section 5.1).
- In a human study on occupation classification with gender-revealing pronouns ("she", "he" and similar) as the impermissible tokens, annotators shown the original dot-product attention of the BiLSTM model labeled 66% of predictions as influenced by gender, while with either the adversarial attention of [[wiegreffe2019attention]] or the paper's own manipulation none of the predictions was marked as gender-influenced — despite all three attention schemes being shown on the same BiLSTM model, whose 96% accuracy relies on gender information; the manipulated explanations also received a higher trustworthiness score than the adversarial attention (Section 5, Table 5).
- The paper reads this as casting doubt on attention's reliability as a tool for auditing algorithms in the context of fairness and accountability: a malicious practitioner could mislead a regulator with manipulated attention-based explanations (Sections 1, 5).

## Limits

- The deception result is a human study with three graduate-student participants, each answering for a set of 50 examples per scheme; the trustworthiness scale and the instructions are in the appendix (Section 5, Appendix A).
- The penalty targets one attention layer's mass on a pre-specified token set; the paper does not claim the scheme hides reliance on features no one thought to list.
- The tasks are classification and synthetic sequence tasks plus one translation pair; the paper's own framing is that the ease of manipulation makes attention unreliable for auditing, not that attention never correlates with importance in any setting.
- Wiegreffe and Pinter's adversarial attention is included as a comparison: the annotators rated its explanations as less trustworthy than the paper's manipulation (1.00 against 2.67 on a 1-4 scale), which the paper attributes to its concentrating all the attention mass on a single uninformative token for most examples (Section 5, Table 5).