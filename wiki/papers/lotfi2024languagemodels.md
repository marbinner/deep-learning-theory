---
type: paper
title: "Non-Vacuous Generalization Bounds for Large Language Models"
authors: [Sanae Lotfi, Marc Finzi, Yilun Kuang, Tim G. J. Rudner, Micah Goldblum, Andrew Gordon Wilson]
year: 2024
venue: "International Conference on Machine Learning (ICML 2024)"
arxiv: "2312.17173"
review: draft
summary: Computes the first non-vacuous generalization bounds for pretrained language models, by compressing GPT-2 variants with SubLoRA on OpenWebText, and finds the bounds improve as the model grows.
---

## What it shows

- Derives a finite-hypothesis compression bound for the unbounded negative log-likelihood objective: the autoregressive model is mixed with a uniform distribution over the vocabulary ("prediction smoothing"), which puts the bits-per-dimension loss of a document in an interval, after which the bound of Theorem A.1 — the empirical risk plus a term in the compressed size of the model, divided by the sample size — applies, and a subsampling extension lets the empirical risk be evaluated on $n=10{,}000$ documents instead of the full OpenWebText corpus. See [[The test loss of a language model is bounded by its empirical loss and its compressed size]].
- Introduces SubLoRA, a nonlinear parameterization that combines low-rank adaptation with training in a random linear subspace, and uses it to pretrain GPT-2 variants from scratch in a form whose weights compress to a few bits by learned quantization and arithmetic coding.
- Computes the first non-vacuous generalization bounds for language models: for GPT-2 small (124M parameters) pretrained on OpenWebText, the bits-per-dimension bound is $12.12$ against a random guess of $15.62$ (Table 1), and the bounds extend to models with up to $849$ million parameters. The uncompressed model, which has the best validation performance, gives vacuous bounds.
- Reports that the bounds improve as the model size grows at a fixed training set: among the sizes from $124$M to $849$M parameters, the smallest model achieves the worst bits-per-dimension bound, and the paper says it is not aware of any convincing demonstration that generalization bounds improve with more parameters on models of practical sizes (while the introduction states that, to the best of its knowledge, the work is the first to show this). See [[Bounds improve as the language model grows from 124 million to 849 million parameters]].
- Reports that breaking the temporal structure of the text by permuting the tokens within each sequence at training makes the top-1 error bound vacuous, while the bits-per-dimension and top-100 error bounds remain non-vacuous (Figure 4).
- Uses the bounds to quantify the value of pretraining: fine-tuning with SubLoRA on QQP and CoLA, a GPT-2 pretrained on OpenWebText gives non-vacuous bounds ($35.27\%$ and $38.89\%$) well below those of a randomly initialized GPT-2 fine-tuned the same way ($71.72\%$ and $53.42\%$) (Table 5).

## Limits

The bounds are computed for models pretrained from scratch in the SubLoRA parameterization, whose generated text is often ungrammatical compared with a standardly pretrained GPT-2 (Appendix F); the paper lists computing bounds on a model that has already been trained in the standard way as an open direction. The samples of the bound are whole documents, so the dependence between the tokens within a document is not exploited and could be. The larger models were pretrained with a small set of hyperparameter settings, so the tightest bounds achievable for them are probably stronger than reported. The bounds say nothing about generalization to tasks or distributions beyond the training corpus.
