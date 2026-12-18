---
type: paper
title: "Task Contamination: Language Models May Not Be Few-Shot Anymore"
authors: [Changmao Li, Jeffrey Flanigan]
year: 2024
venue: "Proceedings of the AAAI Conference on Artificial Intelligence 38(16), 18471–18480"
arxiv: "2312.16337"
doi: 10.1609/aaai.v38i16.29808
summary: Measures task contamination of twelve language models by comparing zero- and few-shot performance on datasets released before and after each model's training-data collection date.
review: draft
---

## What it shows

- On the 192 model/dataset combinations it studies, models beat the majority baseline more often on datasets released before the model's training-data collection date than after, in both zero-shot and few-shot settings, at 99% confidence by the Mann–Whitney U test (Section 4).
- For the 51 model/dataset combinations that are post-collection and have no extracted task examples, only 1 shows a statistically significant improvement over the majority baseline in either setting (Section 7).
- On the Spider semantic-parsing task, the number of exactly matched generations across GPT-3 versions correlates with execution accuracy — the paper reports the correlation as $R = 0.88$ in its text and $R^{2}=0.88$ in the caption of Figure 6 — which the paper reads as evidence that the performance increase comes from contamination (Section 8).
- Names the contaminant "task contamination": the inclusion of task training examples in the pre-training data, which makes the evaluation no longer zero- or few-shot (Section 1).

## Limits

- The chronological analysis has high recall but low precision: other factors could also make performance rise over time, as the paper itself says (Section 2).
- Post-collection datasets may still be contaminated: the paper notes the FOMC dataset was tested by its authors with the GPT-3 series before release, so OpenAI may have seen its content (Section 4, Caveats).
- Task example extraction only applies to instruction-tuned models, and training-data inspection only to models that publish their fine-tuning data (Sections 5 and 6).
- The classification tasks are ones where a fine-tuned pretrained model performs acceptably, chosen deliberately; the paper does not measure the effect on tasks that are hard for a fine-tuned model.
