---
type: paper
title: "Scaling Laws for Precision: Kumar et al. 2024"
authors: [Tanishq Kumar, Zachary Ankner, Benjamin F. Spector, Blake Bordelon, Niklas Muennighoff, Mansheej Paul, Cengiz Pehlevan, Christopher Ré, Aditi Raghunathan]
year: 2024
venue: arXiv preprint
arxiv: "2411.04330"
summary: Fits precision-aware scaling laws on 465 language-model runs in which lower bit precision acts as a smaller effective parameter count, and finds that post-train quantization costs more loss the more tokens a model was trained on.
aliases: ["Kumar et al. 2024"]
review: draft
---

## What it shows

- A suite of 465 OLMo-style [[Transformers|transformer]] language models, from 30 to 220 million non-embedding parameters and from 1.5 to 26 billion tokens, trained in 3 to 16 bits for the weights, the activations and the key-value cache, and post-train quantized to several precisions (Section 2.3, Appendix A).
- The loss degradation from post-train quantization grows with the training data and falls with the parameter count, as a power law in the token-to-parameter ratio times an exponential in the precision, so that beyond a critical data size more pretraining data raises the loss of a model that will be quantized (Section 3.1, Eq. (2), Appendix E.1).
- The bit precision of the weights and the parameter count trade off through an effective parameter count that saturates in the precision, and the three parts of the model enter it as a product, which fits as well as constants fitted on each part alone (Sections 4.1 and 4.2, Eqs. (3) and (4)).
- With a fixed compute budget, the compute-optimal pretraining precision is independent of the budget, at about 7-8 bits for integer-type quantization; when the model size is held fixed, it grows as the logarithm of the budget (Sections 4.3.2 and 4.3.3, Appendix E.2).
- A unified degradation law with a robustification factor and an overtraining factor fits the degradation of models trained and quantized at all the precisions tried, with an $R^2$ of 0.90 over more than 1000 points (Section 5, Eq. (9)).

## Limits

- The title above is the arXiv record's, with the citation key added to set it apart from the wiki's page "Scaling laws for precision", on which the paper's results are recorded; the arXiv record lists the paper as "Scaling Laws for Precision".
- One architecture throughout, a standard Transformer++ trained on the common-crawl split of Dolma; the source says that low-precision training in practice uses architectural changes that close part of the gap to full precision (Section 6).
- The compute saved by halving the precision is less than a factor of two because of systems overhead, and the paper measures loss and not speed (Section 6).
- Loss only, with no downstream evaluation of the models (Section 6).
- The scaling laws are fitted on integer quantization of the forward pass, with simulated quantization on H100 GPUs; the floating-point fits are preliminary, and the effects of mantissa and exponent bits are left to future work (Appendices D and N).
- The fitted constants are not meant to transfer: the source says that they depend on the architecture and the dataset, and that the trends are its contribution (Section 2.2, Appendix K).
