---
type: result
summary: "In experiments with about 160 million parameters, transformers learn to copy with roughly 100 times fewer samples than state space models and generalize to inputs 20 times longer."
rigor: empirical
provenance: published
source: "[[jelassi2024repeat]]"
locator: "Sections 3.2, 3.3 and 4"
assumes: ["[[Copy task]]", "[[Cross-entropy loss]]", "[[AdamW]]"]
unreported: [initialization]
architectures: ["[[Transformers]]", "[[Recurrent networks]]"]
about: ["[[Expressivity of state space models]]"]
review: draft
---

On the [[copy task]], with transformers and Mamba models of about 160 million parameters and an LSTM of about 40 million trained from scratch, transformers learn to copy strings of length at most 300 with roughly 100 times fewer samples than the best state space models, and a transformer trained on strings of length at most 50 generalizes to strings of length 1000 while the Mamba and LSTM models drop to zero accuracy almost immediately. Among pretrained models, the Pythia transformers outperform Mamba models of similar size at copying natural-language and shuffled strings, at phone-book lookup and at answering questions about a long paragraph.

```quote
Clearly, there is a large gap between the transformers and GSSMs. We observe that the transformers need 100x less samples than the best GSSMs to learn the copy task.
[...]
we observe that the performance of the GSSMs (LSTM and MAMBA) drops to zero almost immediately when increasing the input length, while the performance of transformers decays much more gradually with length.
```

## Method

The transformers are GPT-NeoX models of 12 layers, hidden size 1024 and 16 heads, with NoPE, ALiBi, Hard-ALiBi or RoPE positional encodings; the Mamba models have 24 layers, hidden size 1024 and a state dimension of 32; the LSTM has 4 layers of width 1024. The models are trained with [[AdamW]] at a learning rate of $5 \times 10^{-5}$, a linear decay, 300 warmup steps and a weight decay of 0.1, on batches of 64 packed sequences, for 15 epochs for the transformers and Mamba and 300 for the LSTM. The objective is the [[cross-entropy loss]] of the next token, masked so that only the copied output is penalized. The first experiment trains on strings of length at most 300 and evaluates on strings of length 300; the second trains on strings of length at most 50 and evaluates on strings of length up to 1000. The pretrained comparison uses Pythia models of 410 million to 2.8 billion parameters and Mamba models of 360 million to 2.8 billion parameters, all trained on the Pile, evaluated 1-shot without finetuning (two few-shot examples for the phone book and a single demonstration for SQuAD) on strings sampled from C4, on a synthetic phone book and on SQuAD paragraphs binned by length.

## Remarks

- The source does not report the initialization of the trained models, which is why the note lists it under `unreported`.
- The observation is about these architectures at these sizes and lengths. It does not separate the effect of the fixed-size state from the effect of the training procedure, and the paper says the theory bounds the representation while the experiments test what is learned (Section 1).
- The result is consistent with the representational bound of [[A state space model cannot copy inputs longer than its state]], but the experiment also shows a gap in sample efficiency at lengths where the state could in principle hold the string, which the bound does not explain.
- The pretrained models differ in more than their architecture, although they share a tokenizer and a training corpus; the paper says the Mamba models have slightly lower perplexity on the training set for a given size (Section 4.1).
