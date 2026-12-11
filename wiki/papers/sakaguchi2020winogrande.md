---
type: paper
title: "WinoGrande: An Adversarial Winograd Schema Challenge at Scale"
authors: [Keisuke Sakaguchi, Ronan Le Bras, Chandra Bhagavatula, Yejin Choi]
year: 2020
venue: "Proceedings of the AAAI Conference on Artificial Intelligence (AAAI-20)"
arxiv: "1907.10641"
doi: 10.1609/aaai.v34i05.6399
summary: "Introduces WinoGrande, a crowdsourced release of 43,972 Winograd-schema-style pronoun resolution problems, of which AfLite keeps 12,282 as the debiased benchmark on which RoBERTa reaches 79.1% and humans 94.0%."
review: draft
---

## What it shows

- The Winograd Schema Challenge is a set of 273 expert-crafted pronoun resolution problems, and recent language models have reached about 90% accuracy on variants of it (Abstract, Section 1).
- WinoGrande is a crowdsourced dataset of 44k problems in the WSC style, built in two steps: a crowdsourcing procedure, then systematic bias reduction with the AfLite algorithm, which generalizes human-detectable word associations to machine-detectable embedding associations (Abstract, Section 2).
- Crowd workers wrote twin sentences, pairs of nearly identical sentences that differ by a trigger word which flips the correct answer, under constraints on topic, length and lexical overlap; 77k questions (38k twins) were collected, and validation by three workers per question left 68% of them, 53k, valid (Section 2).
- AfLite fine-tunes RoBERTa on 6k instances, computes embeddings for the remaining 47k, and iteratively removes the instances on which an ensemble of 64 linear classifiers predicts the correct answer more often than a threshold; the debiased dataset has 12,282 instances, split into 9,248 training, 1,267 development and 1,767 test problems (Section 3).
- The 31k problems that AfLite filtered out are released as additional training data, so that WinoGrande_all has 43,972 problems: 40,938 training, 1,267 development and 1,767 test (Section 3).
- The best baseline, RoBERTa, reaches 79.1% test accuracy on the debiased set, against 94.0% for the majority vote of three crowd workers; the information-retrieval and language-model baselines are at chance level (Table 3, Section 4.2).
- RoBERTa's test accuracy rises from 50.4% at 160 training examples to 79.1% at 40,938, and the paper estimates that more than 118k training instances would be needed for human-level performance (Table 4, Section 4.2).
- Fine-tuning RoBERTa on WinoGrande gives state-of-the-art results on WSC (90.1%), DPR (93.1%), COPA (90.6%), KnowRef (85.6%) and Winogender (97.1%) (Abstract, Table 6).

## Limits

- The accuracies the paper reports are for the debiased development and test sets, at training sizes from 160 to 40,938 problems, and the paper reports no single score for the benchmark (Table 3, Table 4).
- The paper says that the improvements on the related benchmarks may also reflect spurious biases in those datasets, and leaves open how much of them is due to bias rather than to better commonsense reasoning (Section 5.3).
- The paper measures the effect of AfLite by the KL divergence between the distributions of the two answer options, 2.53 before filtering and 0.12 after, and does not claim that the debiased problems are free of dataset-specific bias (Section 3, Figure 1).
