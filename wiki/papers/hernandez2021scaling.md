---
type: paper
title: "Scaling laws for transfer​"
authors: [Danny Hernandez, Jared Kaplan, Tom Henighan, Sam McCandlish]
year: 2021
venue: "arXiv preprint"
arxiv: "2102.01293"
summary: Measures the amount of in-domain data that pretraining is worth, and finds that in the low-data regime it is a power law in the number of parameters and the size of the fine-tuning set.
review: draft
---

## What it shows

- For Transformer language models pretrained on a corpus of natural language and fine-tuned on Python code, the *effective data transferred* `D_T`, the amount of additional Python that a model of the same size trained from scratch would have needed to reach the same loss, is fitted by `D_T = k (D_F)^alpha (N)^beta` in the low-data regime (Eq. 1.1), where `D_F` is the fine-tuning set and `N` the number of non-embedding parameters.
- The fit covers over four orders of magnitude in model size and three in the fine-tuning set, with `k = 1.9e4`, `alpha = 0.18` and `beta = 0.38` for transfer from text to Python, and `k = 2.1e5`, `alpha = 0.096` and `beta = 0.38` for transfer from an equal mix of text and non-Python code (Table 1).
- Pre-training therefore multiplies the fine-tuning set by a factor that falls as the fine-tuning set grows, `(D_F + D_T)/D_F ≈ D_T/D_F = k N^beta / (D_F)^(1-alpha)` (Eq. 1.2).
- At a fixed size of the fine-tuning set, from-scratch models become data-limited and stop improving as the model grows, while pretrained models continue to improve with a reduced slope (Figure 3).
- In the high-data regime, pretraining can reduce the effective data: small fine-tuned models did not reach from-scratch performance even when trained on 10 or 100 times the data that a from-scratch model needs. The authors call this *ossification* (Section 3.1).
- Ignoring the cost of pretraining, fine-tuning is more compute efficient than training from scratch in the low-data regime, and it is easier to be on the compute-efficient frontier (Section 3.2).

## Limits

- The authors measured transfer only from text and text-plus-code to Python, only in an unsupervised fine-tuning setting, and only for Transformers (Section 5). They say it is unclear whether a power law would fit a broad set of distribution pairs, or hold in a supervised or reinforcement-learning setting.
- The models were not tuned for fine-tuning or for code; the hyperparameters were those tuned for training from scratch on natural language, and on small datasets training ended before the warm-up had finished (Section 5).
- No good closed-form fit was found for the from-scratch Python runs, so the unified scaling law for the loss of a fine-tuned model, Eq. (6.1), is obtained by substituting the transfer law into the language-model law of [[kaplan2020scaling]] rather than by fitting the fine-tuned loss directly (Section 6.1; Appendix E).
- The fit breaks down outside the low-data regime: for the text-plus-code pretraining the law no longer fits in the medium-data regime (Appendix D), and the paper's authors attribute part of this to the poor conditioning of the interpolation and to the little tuning they did there.
- The zero-shot and few-shot estimates of Section 6.2 extrapolate two orders of magnitude up in model size and five orders down in data, and equate data in context with data fine-tuned on; the authors call the analysis relatively speculative.
