---
type: paper
title: "Using DeepSpeed and Megatron to Train Megatron-Turing NLG 530B, A Large-Scale Generative Language Model"
authors: [Shaden Smith, Mostofa Patwary, Brandon Norick, Patrick LeGresley, Samyam Rajbhandari, Jared Casper, Zhun Liu, Shrimai Prabhumoye, George Zerveas, Vijay Korthikanti, Elton Zhang, Rewon Child, Reza Yazdani Aminabadi, Julie Bernauer, Xia Song, Mohammad Shoeybi, Yuxiong He, Michael Houston, Saurabh Tiwary, Bryan Catanzaro]
year: 2022
venue: "arXiv preprint"
arxiv: "2201.11990"
doi:
summary: Reports the training of Megatron-Turing NLG 530B, a dense autoregressive transformer language model, with its 3D parallelism, its 15-dataset corpus and its zero-, one- and few-shot results.
review: draft
---

## What it shows

- Abstract, Section 1 and Section 8: Megatron-Turing NLG 530B (MT-NLG) is a joint Microsoft and NVIDIA dense transformer language model with 530 billion parameters, which the paper calls the largest monolithic language model trained at the time.
- Section 3.1, Table 1: the training corpus is 15 datasets, 11 taken from The Pile plus two Common Crawl snapshots, RealNews and CC-Stories, totalling 339 billion tokens; the datasets are blended into heterogeneous batches by the sampling weights in the table.
- Section 3.2: the model has 105 layers, a hidden dimension of 20,480 and 128 attention heads, a sequence length of 2,048 and a global batch size of 1,920. It is trained for 270 billion tokens with Adam at a learning rate of $5.0\cdot10^{-5}$, one billion tokens of linear warmup and a cosine decay to 10% of the rate over 340 billion tokens, with weight decay 0.1 and a normal initialization of standard deviation $4.0\cdot10^{-3}$.
- Section 2.3: training uses mixed precision in 16-bit bfloat on 560 DGX A100 nodes of the Selene supercomputer.
- Section 4: on zero-, one- and few-shot evaluations MT-NLG establishes new state-of-the-art results on LAMBADA (Table 2), reports 83.19 few-shot accuracy on PiQA, the highest among the language models in Table 4 but below the supervised UNICORN baseline's 90.10, and is competitive on BoolQ, RACE-h, HellaSwag, WinoGrande, ANLI-R2, HANS and WiC; the paper reports a validation cross-entropy of 1.85 after 270 billion tokens.
- Section 5: the model, trained without anti-bias countermeasures, is biased towards male identifiers in the occupation-association test and shows gender stereotypes in the adjective co-occurrence test; for ethnicity it associates more positive adjectives with the White ethnicity and offensive adjectives with the others, and its sentiment test finds more negative words for the Black ethnicity; for religion, the co-occurrence test mostly finds no negative words used with higher frequency; the paper says such a model should not be deployed without anti-bias countermeasures.

## Limits

- The paper reports evaluations of one model and does not compare training recipes at several sizes, so it does not establish a scaling law.
- The bias measurements use the templates and word lists of the paper and the authors say they are not directly comparable with those reported for GPT-3.
- The paper gives no feed-forward width, activation, normalization, positional encoding, vocabulary or tokenizer, nor any post-training, and it publishes no weights or configuration file.
