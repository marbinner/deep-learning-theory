---
type: paper
title: "Model Editing at Scale leads to Gradual and Catastrophic Forgetting"
authors: [Akshat Gupta, Anurag Rao, Gopala Anumanchipalli]
year: 2024
venue: "Findings of the Association for Computational Linguistics: ACL 2024"
arxiv: "2401.07453"
summary: Edits GPT-2 XL and GPT-J sequentially with ROME and MEMIT and finds that the models first forget edited and downstream knowledge gradually and then abruptly, as the edited layers drift from their original weights.
review: draft
---

## What it shows

- Makes multiple sequential edits to GPT-2 XL (1.5B) and GPT-J (6B) with ROME, MEMIT, MEND and constrained fine-tuning on CounterFact, and measures editing proficiency, forgetting of previously edited facts and performance on four GLUE tasks.
- Finds that ROME edits successfully until an inflection point that can come as early as 100 edits or as late as 1,000, while neighborhood accuracy declines continuously before it.
- Finds two phases of forgetting for ROME and MEMIT: a gradual loss of previously edited facts and downstream ability, followed by an abrupt catastrophic loss at an inflection point.
- Finds that the distance between the edited layer's weights and its original weights grows gradually and then spikes at the inflection point, and that a single disabling edit, edited first, is enough to cripple ROME.
- Reports that MEMIT has a longer gradual phase (about 1,400 edits in the run reported) and forgets fewer previously edited facts than ROME, but also reaches catastrophic forgetting.

## Limits

The experiments edit one fact at a time, even for MEMIT, which can make batched edits; batched editing and combinations of batches are left for future work. The models are 1.5B and 6B parameters, and the authors say larger models may behave differently. The paper does not propose a method that avoids the forgetting it reports.
