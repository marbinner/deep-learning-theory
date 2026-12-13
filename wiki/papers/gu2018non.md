---
type: paper
title: "Non-Autoregressive Neural Machine Translation"
authors: ["Jiatao Gu", "James Bradbury", "Caiming Xiong", "Victor O. K. Li", "Richard Socher"]
year: 2018
venue: "International Conference on Learning Representations (ICLR 2018)"
arxiv: "1711.02281"
summary: "A decoder that emits every target word in parallel from the source and a length, trained by distillation from an autoregressive teacher, with token fertilities as a latent variable and policy-gradient fine-tuning."
review: draft
---

## What it shows

- Replaces the autoregressive decoder by one that predicts every word of the target in parallel, conditioned only on the source representation and on the length of the target, which lowers inference latency by an order of magnitude at a cost of as little as 2.0 BLEU against the autoregressive teacher (Abstract, Section 3).
- Initializes the decoding process from copies of the source inputs, either uniformly or by a fertility prediction, because omitting the inputs of the first decoder layer entirely or using only positional embeddings gave very poor performance (Section 3.2).
- Trains the model by sequence-level knowledge distillation: an autoregressive teacher is trained on an existing corpus and its greedy outputs on that corpus become the targets of the student (Section 4.1); the token fertilities of the alignment are the latent variable that says which source position each target position copies (Section 3.3).
- Fine-tunes the distilled model on a weighted sum of three terms: the word-level knowledge-distillation loss against the teacher, an expectation of the same term over the predicted fertilities whose gradient is estimated by REINFORCE with a baseline, and the term of the external fertility model trained by ordinary backpropagation; on IWSLT the fine-tuning lifts the model from 25.20 to 26.52 BLEU on the development set, and it does not converge with reinforcement learning alone or with the backpropagated term alone (Section 4.2, Eq. 11, Section 5.3, Table 2).
- Uses, in its experimental setup, one byte-pair encoding vocabulary shared by the two languages of its WMT datasets, with the encoder and the decoder word embeddings shared, and separate vocabularies and embeddings on IWSLT (Section 5.1).

## Limits

- The sharing of the two embedding matrices is one clause of the experimental setup; the paper gives no experiment that ties or unties them, and measures nothing about what the sharing changes.
- The quality of the model is measured against an autoregressive teacher of the same architecture family and the same sizes and hyperparameters, except for the positional self-attention and the fertility prediction modules of the student, and the improvements it reports are against that teacher (Section 5.1).