---
type: result
summary: Across twelve language models and sixteen classification tasks, models beat the majority baseline more often on datasets released before the model's training-data collection date than after, in zero-shot and few-shot settings alike.
rigor: empirical
provenance: published
source: "[[li2024task]]"
locator: "Section 4"
assumes: ["[[Task evaluation datasets with known release dates]]"]
unreported: [target, algorithm, initialization, objective, regime]
shows: ["[[Benchmark contamination]]"]
review: draft
---

Twelve language models — the GPT-3 series (davinci through GPT-3.5-T) and seven open models (Fairseq MoE, GPT-J, OPT, BLOOM, LLaMA, Alpaca, Vicuna) — were evaluated zero-shot and few-shot on 16 classification tasks and one semantic-parsing task of [[Task evaluation datasets with known release dates]]. Of the 192 model/dataset combinations, 136 used datasets released before the model's training-data collection date and 56 after. The share of combinations in which the model beats the majority baseline — and beats it significantly at the 99% level by a $t$-test — is larger in the pre-collection set, the difference between the two sets significant at the 99% confidence level by the Mann–Whitney U test, in both the zero-shot and the few-shot setting. The authors read this as indicating the possibility of task contamination for both the open LLMs and the GPT-3 series (Section 4), which would make the evaluation no longer zero- or few-shot.

```quote
With 12 models and 16 datasets, we have 192 model/dataset combinations. Of these combinations, 136 the datasets were released before the LLM training data collection date (pre-collection) and 56 the dataset were release after (post-collection). For both sets, we compute the percentage of model/dataset combinations for which the model beats the majority baseline, both zero-shot and few-shot. [...] Using the Mann-Whitney U test (Mann and Whitney 1947), we find the difference in those above the majority baseline between pre- and post-collection populations to be statistically significant at the 99% confidence level for both zero and few shot settings.
```

## Method

The paper's own method: for each model, the release date of each dataset and the date its training data was collected (Table 1 of the source), and zero-shot and few-shot accuracy of each model on each dataset against the majority baseline, computed with a $t$-test and compared across the two sets with the Mann–Whitney U test. Two confounds are controlled in the source: tasks known to be hard for language models were removed, and the release date shows no correlation with the accuracy of a fine-tuned pretrained baseline ($R^2 = 0.001$, Figure 4 of the source), so the tasks did not become harder over time. The authors say the chronological analysis has high recall but low precision: a rise over time could have another cause.

## Remarks

- The result is an observation of one quantity on released models and released datasets; it does not measure how much of the performance above the baseline contamination accounts for. The paper says of its own Spider analysis that "we still cannot determine the extent of the contamination's effect on performance improvement".
- Post-collection datasets may themselves be contaminated: the paper names FOMC, whose authors tested with the GPT-3 series before release.
