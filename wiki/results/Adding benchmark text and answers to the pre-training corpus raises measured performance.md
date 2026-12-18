---
type: result
summary: GPT-2 models pre-trained from scratch on a corpus given the input texts of four benchmarks score higher on them than the same models on a clean corpus, and more when the corpus also carries the prompts and the ground-truth answers.
rigor: empirical
provenance: published
source: "[[jiang2024investigating]]"
locator: "Section 4.1, Tables 2 and 3"
assumes: ["[[Evaluation datasets of released benchmarks]]", "[[Pre-training from scratch on a subsampled Pile corpus]]"]
unreported: [target, regime]
architectures: ["[[Transformers]]"]
shows: ["[[Benchmark contamination]]"]
review: draft
---

GPT-2-small (124M parameters) was pre-trained from scratch, three seeds each, on a subsampled Pile corpus of 3.3B tokens in three versions: clean (original), with the input texts of the SST-2, MMLU, CNN/DailyMail and SQuAD evaluation samples added (text), and with the evaluation prompt and the ground-truth answer added after each text as well (ground truth). Every model was then evaluated on the four benchmarks. Text contamination raised SST-2 accuracy from $48.34 \pm 2.32$ to $54.89 \pm 0.80$ and CNN/DailyMail ROUGE-1 from $24.76 \pm 1.33$ to $26.84 \pm 0.45$ over the clean corpus; ground-truth contamination raised them further on CNN/DailyMail, to $28.80 \pm 0.08$ ROUGE-1, and raised SQuAD F1 from $9.07 \pm 0.19$ to $11.45 \pm 0.58$. The effect of ground-truth contamination persists at 774M parameters on a larger corpus, on CNN/DailyMail and on MMLU, which is hard for GPT-2-small (Section 4.4, Table 4).

```quote
GPT-2-small$_{\textit{text}}$ is the text contamination version of the model. We only add the texts of the corresponding evaluation samples to the training data to ensure that all the texts in the evaluation dataset were 100% contaminated in the pre-training corpus. [...] GPT-2-small$_{\textit{gt}}$ is the ground-truth contamination variation of the model. On top of the text contamination, we add the same prompt used for evaluation and the ground truth (e.g. labels) following the text for each dataset; that is, in the format as "text + prompt + ground truth". [...] The introduction of contamination, either in the text or ground truth, improves model performance compared to the original pre-trained GPT-2 model. [...] Conversely, ground-truth contamination generally yields significant performance improvements.
```

## Method

Pre-training from scratch with GPT-2-small (124M) and GPT-2-large (774M), on a subsampled Pile corpus of 3.3B tokens (Section 3.1 of the source), each configuration three runs with seeds 42, 1234 and 2023 (Appendix A of the source). Contamination was injected deliberately: either the input texts of every evaluation sample of SST-2, MMLU, CNN/DailyMail and SQuAD V1, or those texts with the evaluation prompt and the ground-truth answer, inserted once each into the corpus. Evaluation followed standard protocols: label scoring over ten prompts for SST-2, the official MMLU implementation, and the official SQuAD implementation with F1.

## Remarks

- The numbers of the quote and of the table are the paper's; on SST-2, ground-truth contamination does not beat text contamination, which the paper attributes to the prompts and labels adding noise to short inputs.
- The effect of repeating the contamination was measured separately and is not part of this statement.
- The MMLU task is near chance for GPT-2-small; the improvement there is small in absolute terms.
