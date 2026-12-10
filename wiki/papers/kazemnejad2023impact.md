---
type: paper
title: "The Impact of Positional Encoding on Length Generalization in Transformers"
authors: [Amirhossein Kazemnejad, Inkit Padhi, Karthikeyan Natesan Ramamurthy, Payel Das, Siva Reddy]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2305.19466"
summary: Compares five positional encoding schemes and no encoding on ten reasoning tasks and finds that decoder-only transformers without positional encoding length-generalize better than any explicit scheme.
review: draft
---

## What it shows

- Compares, on ten synthetic reasoning and mathematical tasks, decoder-only transformers of about 107 million parameters trained from scratch with absolute position embeddings (APE, sinusoidal), T5's relative bias, ALiBi, rotary embeddings, and no positional encoding (NoPE), with three seeds per task and encoding (Sections 3 and 4).
- Reports that on lengths longer than those seen in training, T5's relative bias is the best of the explicit encodings, ALiBi is in the middle, and APE and rotary are the worst; NoPE performs on par with or better than the best explicit encoding, and does so with no extra computation (Section 4, Figures 1 to 3, Appendix E).
- Proves that the first layer of a NoPE decoder-only transformer can compute the absolute positions of the input, and that subsequent layers can implement a relative encoding on top of them, so NoPE can represent both kinds of encoding (Section 5.1, Theorems 1 and 2).
- Measures the attention patterns and finds that NoPE is closest to T5's relative bias and furthest from APE and rotary, and that NoPE and T5's relative bias attend to both near and distant positions while ALiBi attends mostly to recent ones (Sections 5.2 and 6.1, Figures 4 and 7).
- Finds that a scratchpad improves accuracy only on the addition task and not on the other mathematical tasks, and that its format changes the result, so a scratchpad does not remove the need for an encoding that length-generalizes (Section 6, Figure 6).
- Reports that three 1-billion-parameter models trained on sequences of 1024 tokens of StarCoder have similar perplexity in distribution, that rotary fails at longer contexts, and that NoPE and ALiBi generalize to about twice the training context, with ALiBi more stable beyond it (Appendix F).

## Limits

The main experiments train models of about 107 million parameters from scratch on synthetic tasks, with training instances of up to 20 tokens and test instances of up to 40; the paper says it could not study how large-scale pretraining affects the encodings, and its 1B-scale check is on language-model perplexity rather than downstream tasks. The ranking is an aggregate over ten tasks and three seeds, not a claim that NoPE wins every task. The theorems are constructions of weights that compute positions, not statements that training finds them. The paper reports that ALiBi's apparent length generalization on natural text can be reproduced by a window attention mask, citing Chi et al. (2023), and that perplexity does not always align with downstream performance.
