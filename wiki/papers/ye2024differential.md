---
type: paper
title: "Differential Transformer"
authors: [Tianzhu Ye, Li Dong, Yuqing Xia, Yutao Sun, Yi Zhu, Gao Huang, Furu Wei]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2410.05258"
summary: "Introduces differential attention, which computes attention scores as the difference of two softmax attention maps, and reports that a transformer built from it matches a larger transformer with fewer parameters or training tokens."
review: draft
---

## What it shows

- Defines differential attention: the queries and keys are split into two groups, two softmax attention maps are computed, and the second, multiplied by a learnable scalar, is subtracted from the first (Section 2.1, Eqs. 1 and 2). The scalar is reparameterized through four learned vectors and a constant, and its default initialization rises with depth, from 0.2 at the first layer towards 0.8 at the deepest.
- Defines multi-head differential attention: each head keeps its own projections, the scalar is shared between the heads of a layer, each head output is normalized by RMSNorm and multiplied by a fixed factor of one minus the scalar's initial value, and the concatenation is projected once more (Section 2.1, Eq. 3). The number of heads is half that of a transformer of the same width, chosen to align the parameter count and the computational cost.
- Trains 3B-parameter language models on 1T tokens and reports a higher average zero-shot accuracy on seven tasks than well-trained transformer models of the same size (Table 1: an average of 60.6, against 57.5 and 56.8 for the two that report one).
- Reports that the fitted scaling curves reach a given validation loss with about 65% of the model size or of the training tokens of a transformer: 6.8B against 11B and 7.8B against 13.1B parameters in the size sweep, and 160B against 251B tokens in the token sweep (Section 3.2, Figure 3).
- Extends the 3B models to 64K context and reports lower cumulative average negative log-likelihood on book data than the transformer (Section 3.3, Figure 4).
- Reports higher multi-needle retrieval accuracy at 4K (Table 2: 0.85 against 0.55 with six needles and two query cities), and at 64K a 76% accuracy improvement over the transformer when the needle is at 25% depth (Section 3.4, Figure 5).
- Reports that the model puts more normalized attention on the answer span and less on the noise context than the transformer in the retrieval task (Table 3: attention noise 0.01 to 0.02 against 0.49 to 0.54).
- Reports lower accuracy variance under permutations of in-context examples and higher many-shot accuracy, by 5.2% to 21.6% on average over four datasets (Section 3.5, Figures 6 and 7).
- Reports fewer contextual hallucinations on three summarization and three question-answering datasets, judged by GPT-4o (Table 4), and smaller top activation values in attention logits and hidden states (Table 5), with the 4-bit quantized model matching the 6-bit transformer on HellaSwag (Figure 8).
- Ablates the design on 1.4B models: removing the headwise normalization degrades the validation loss, and constant initializations of the scalar (0.8 and 0.5) change it little (Table 6).

## Limits

The evidence for the gain is empirical: the paper states no theorem about what differential attention computes, and it supports the claim that the subtraction cancels attention noise by the attention scores of Table 3 in one retrieval task and by the downstream results. Appendix G derives that the gradients of the parameters of the two kinds of attention have the same magnitude up to constant factors, which is an argument about the gradient flow of training and not about what the layer computes. The comparisons of Table 1 are against previously trained transformer models, not against a transformer trained in the same setting; the matched comparison on 350B tokens is in Appendix B. The training recipe, data and tokenizer follow StableLM-3B-4E1T, and the largest model trained is 13.1B parameters. The implementation reuses FlashAttention through a customized kernel, and the measured throughput is 5% to 12% lower than the transformer's in the settings of Table 7.
