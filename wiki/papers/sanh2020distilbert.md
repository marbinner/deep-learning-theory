---
type: paper
title: "DistilBERT, a distilled version of BERT: smaller, faster, cheaper and lighter"
authors: [Victor Sanh, Lysandre Debut, Julien Chaumond, Thomas Wolf]
year: 2019
venue: "NeurIPS 2019 Workshop on Energy Efficient Machine Learning and Cognitive Computing"
arxiv: "1910.01108"
summary: "Introduces DistilBERT, a 6-layer BERT student pre-trained by distillation with a triple loss of masked language modelling, a loss on the teacher's softened outputs and a cosine loss, and initialized from every other layer of BERT-base."
review: draft
---

## What it shows

- Pre-trains DistilBERT, a BERT student with half the layers and no token-type embeddings or pooler, by knowledge distillation during pre-training: it reports the model as 40% smaller than BERT-base, retaining 97% of its language understanding capabilities and 60% faster at inference on CPU with a batch size of 1 on the STS-B task (Abstract, Sections 3 and 4).
- The pre-training loss is a triple loss: the masked language modelling loss, a distillation loss over the temperature-softened output distribution of the teacher, and a cosine embedding loss that aligns the directions of the student's and the teacher's hidden states (Section 2). An ablation on the GLUE macro-score removes each part (Table 4).
- The student is initialized from the teacher by taking one layer out of two, and this initialization matters: the ablation reports that random-weight initialization loses 3.69 GLUE macro-score points against the triple loss with teacher-weight initialization (Sections 3 and 4.2).
- The student is trained on the same corpus as BERT — English Wikipedia and the Toronto Book Corpus — with dynamic masking, without the next-sentence prediction objective, on batches of up to 4K examples with gradient accumulation, on 8 16GB V100 GPUs for approximately 90 hours (Section 3).

## Limits

The paper is a system and empirical paper: the size and speed claims are measurements on the released checkpoint — 66M parameters and a 60% inference-time reduction on CPU against BERT-base, 97% of BERT's GLUE score — under the settings of the paper. It does not report the number of pre-training tokens, the optimizer or its hyperparameters, and it does not compare distillation against training the same 6-layer model from scratch on matched data and compute.
