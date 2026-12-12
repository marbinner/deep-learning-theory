---
type: result
summary: On five classification datasets, the fraction of predictions that change when the demonstrations are shuffled is less than half as large at 1000 shots as at 10 shots, so long-context in-context learning is less sensitive to example order.
rigor: empirical
provenance: published
source: "[[bertsch2024longcontext]]"
locator: "Section 4 and Figure 4"
about: ["[[Many-shot in-context learning]]", "[[In-context learning]]"]
assumes: ["[[Tasks with input-output demonstrations]]", "[[Many-shot in-context learning (definition)]]", "[[Causal language modeling on natural text]]", "[[Initialization from a pretrained language model]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On five natural-text classification datasets, the fraction of predictions that change when the input demonstrations are reordered falls as the number of demonstrations grows. Across all datasets, the percentage of labels flipped by shuffling in 1000-shot in-context learning is less than half the percentage flipped in 10-shot in-context learning. Some sensitivity to order persists at the longest contexts; the paper's claim is that the effect weakens substantially, not that it disappears.

```quote
Many models exhibit strong sensitivity to example order in-context (Lu et al., 2022). We examine this by measuring the percentage of predictions that change when the input is reordered (averaged over 3 shuffles). Figure 5 shows that, while some sensitivity to order persists, this effect weakens substantially with longer context. Across all datasets, the percent of labels flipped by shuffling in 1000-shot ICL is less than half the percentage flipped in 10-shot ICL.
```

## Method

Empirical. [[bertsch2024longcontext]] evaluate on five classification datasets, TREC, TREC-fine, NLU, Banking-77 and Clinic-150, with 6 to 151 labels, and one summarization dataset, SAMSum. The models are Llama-2 with 4K, 32K and 80K context windows, Mistral-7B-v0.2 and Qwen 2.5-7B; the 32K and 80K Llama-2 models are versions of Llama-2-7b finetuned for the longer contexts, the Mistral model is Mistral-7B-Instruct-v0.2 and the Qwen model is Qwen2.5-7B (Appendix H.1). The accuracy is measured with constrained decoding, which restricts every prediction to a valid label (Section 2). The number of predictions that change when the demonstrations are reordered is the average over three shuffles, plotted against the number of demonstrations in Figure 4. The comparison in the statement is between 10-shot and 1000-shot in-context learning.

## Remarks

- The result is measured on classification tasks with demonstrations drawn from the training split; the paper says it focuses on classification to avoid the difficulty of scoring generated text.
- The paper's text refers to Figure 5 for the order result, while the order result is plotted in Figure 4 and the label-sorting result in Figure 5; the quote keeps the source's words.
- The result does not say that order never matters at long context: the paper reports that some sensitivity persists.
