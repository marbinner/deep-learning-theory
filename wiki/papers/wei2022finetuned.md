---
type: paper
title: "Finetuned Language Models Are Zero-Shot Learners"
authors: [Jason Wei, Maarten Bosma, Vincent Y. Zhao, Kelvin Guu, Adams Wei Yu, Brian Lester, Nan Du, Andrew M. Dai, Quoc V. Le]
year: 2022
venue: "International Conference on Learning Representations (ICLR) 2022"
arxiv: "2109.01652"
url: "https://iclr.cc/virtual/2022/poster/6254"
summary: Introduces instruction tuning, the finetuning of a 137B language model on 62 datasets described by natural-language instruction templates, and reports that the resulting FLAN model does better zero-shot on held-out task clusters.
review: draft
---

## What it shows

- Instruction tuning, finetuning a pretrained language model on a mixture of tasks phrased as instructions, improves its zero-shot performance on tasks of a type it was not trained on (Abstract, Section 1).
- FLAN is LaMDA-PT, a dense left-to-right decoder-only transformer of 137 billion parameters, finetuned on 62 text datasets from Tensorflow Datasets, each described by one of ten hand-written instruction templates, and grouped into twelve task clusters (Sections 2.1 and 2.4).
- A dataset counts as unseen only when no dataset of its task cluster was in instruction tuning, so one checkpoint is trained per held-out cluster; with the best development-set template, zero-shot FLAN beats zero-shot GPT-3 175B on 20 of the 25 datasets evaluated and beats its few-shot performance on 10 of them (Sections 2.2 and 3).
- Instruction tuning improves performance on tasks that are naturally verbalized as instructions and not on tasks that are already language modelling, such as commonsense reasoning and coreference resolution phrased as sentence completion: on seven such tasks it beats its unmodified base on only three (Section 3).
- Adding task clusters to instruction tuning keeps improving zero-shot performance on the held-out clusters, with no saturation over the seven clusters tested (Section 4.1).
- The gain depends on model scale: it is large for the two models of about 100 billion parameters and negative for models of 8 billion parameters and below, which the paper suggests is because the mixture fills their capacity (Section 4.2).
- Removing the instructions from the finetuning data, with inputs and outputs only or with the name of the task in place of them, makes performance on the held-out clusters much worse than natural instructions do (Section 4.3).
- Few-shot exemplars at inference time and continuous prompt tuning both work better on top of instruction tuning (Sections 4.4 and 4.5).

## Limits

- The paper measures task performance of one finetuned checkpoint per held-out cluster; it draws no conclusion about which task cluster contributes to which evaluation cluster (Section 4.1).
- The assignment of datasets to task clusters involves judgement, which the paper lists among the limits of the study, and only short single-sentence instructions are explored (Section 6).
- Examples of the evaluation datasets may have appeared in the pretraining corpus; the post-hoc contamination analysis finds no correlation between overlap and performance, and marks ReCoRD and PIQA with an asterisk because each lost more than 1% on the clean subset (Appendix C).
- The instruction-tuning data is a mixture of existing datasets, capped at 30,000 training examples each, and not a new corpus; the paper releases the loading code, not a dataset of its own (Section 1, Appendix G).
