---
type: paper
title: "Effective Long-Context Scaling of Foundation Models"
authors: [Wenhan Xiong, Jingyu Liu, Igor Molybog, Hejia Zhang, Prajjwal Bhargava, Rui Hou, Louis Martin, Rashi Rungta, Karthik Abinav Sankararaman, Barlas Oguz, Madian Khabsa, Han Fang, Yashar Mehdad, Sharan Narang, Kshitiz Malik, Angela Fan, Shruti Bhosale, Sergey Edunov, Mike Lewis, Sinong Wang, Hao Ma]
year: 2023
venue: "Proceedings of the 2024 Conference of the North American Chapter of the Association for Computational Linguistics: Human Language Technologies (Volume 1: Long Papers) (NAACL 2024), 4643–4663"
arxiv: "2309.16039"
summary: Builds long-context language models by continual pretraining from Llama 2 up to 32768 tokens, raises the rotary base frequency from 10000 to 500000, and compares the positional-encoding variants on perplexity and retrieval.
review: draft
---

## What it shows

- Builds long-context models by continually pretraining Llama 2 checkpoints on 400 billion tokens organised as long sequences, 32768 tokens for the 7B and 13B variants and 16384 for the 34B and 70B (Introduction; Section 2.1).
- Reports a power-law fit of the validation loss in the context length, the loss falling as a power of the context length plus a constant, with a different set of fit parameters for each model size (Figure 1).
- Reports that with the Llama 2 positional encoding untouched the model could not attend beyond about 4000 to 6000 tokens even after long-context continual pretraining, measured by a first-sentence-retrieval probe, and hypothesises that this comes from the decay the rotary embedding imposes on the scores of distant tokens (Section 4.1, footnote 3).
- Reports the ablation of positional-encoding variants on 7B models continually pretrained from the same checkpoint with 80 billion tokens at 32768-token sequences: the rotary embedding with the base frequency raised from 10000 to 500000 (RoPE ABF) has the lowest validation perplexity on Books, CommonCrawl and Wikipedia (6.323, 6.780, 3.771, against 6.548, 6.816, 3.802 for the plain rotary embedding), and is the only variant that keeps its performance over the whole 32768-token window on the retrieval probe (Table 5, Figure 5(b)).
- Reports that the [[xPos]] variant, which smooths the high-frequency component and is claimed to extrapolate better, gives no substantial gain here and does not extrapolate better than the rotary embedding once both use the adjusted base (Section 4.1 and Appendix C).
- Proves a bound (Appendix B, Theorem 1) on the sine similarity between the images of two consecutive positions under position interpolation and under the adjusted base frequency, which in the limit of a large head dimension tend to $\alpha(\log b_{\text{freq}})^{-1}$ and $(\log b_{\text{freq}} + \log \beta)^{-1}$; the paper reads the larger value of the latter as a finer separation of neighbouring positions and hypothesises this is why the adjusted base does better on downstream tasks.
- Reports the effect of the data mix and of the training curriculum: the data mix the paper trains with — the Llama 2 datasets together with new long-text data and an adjusted mix ratio — gives significant improvements on long-context tasks over the 7B Llama 2 model (Table 7, first two rows); the paper finds no major benefit in the length distribution alone, a model trained mostly on short documents still obtaining most of the gain and up-weighting the existing long texts not clearly improving over the paper's mix, and finds the quality of the corpus matters more than the length of its documents (Sections 4.2 and 4.4).

> [!notation]
> - $c$ — the context length in tokens, as the argument of the loss fit of the paper.
> - $n_{\text{train}}$ — the context length the model was pretrained or fine-tuned at, in tokens; $16384$ for the 34B and 70B models and $32768$ for the 7B and 13B.
> - $b_{\text{freq}}$ — the base frequency of the rotary embedding, $10000$ in Llama 2 and $500000$ in the models this paper trains. The source writes `b`.
> - $\alpha$ — the factor by which position interpolation scales the position indices.
> - $\beta$ — the factor by which the adjusted base frequency divides the rotary angles.
> - $\gamma$ — the constant of the loss fit $L(c) = (\alpha_1/c)^{\alpha_2} + \gamma$; the source writes `L`, `\alpha`, `\beta` and `\gamma` for the loss and its three fit parameters.

## Limits

- The comparison of positional-encoding variants is on 7B models continually pretrained from one checkpoint with 80 billion tokens; the perplexity numbers of Table 5 are for the 7B comparison only. The 70B model is trained with the adjusted base frequency, and the paper's comparison of positional encodings at that size is the two variants of its own method — the adjusted base with the rotary embedding against the adjusted base with the xPos encoding (Section 2.1, Appendix C); it reports no comparison of the 70B model against the unadjusted base.
- The bound of Appendix B compares two embeddings as curves and its reading of the result is a hypothesis the paper states as such; it says nothing about training.
- The paper reports the loss fit in the context length as a motivation for context length as a scaling axis; it does not analyse why the rotary decay limits attention, and its account of the failure is a hypothesis stated before the ablation.