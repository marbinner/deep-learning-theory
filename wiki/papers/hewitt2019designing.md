---
type: paper
title: "Designing and Interpreting Probes with Control Tasks"
authors: [John Hewitt, Percy Liang]
year: 2019
venue: "Proceedings of the 2019 Conference on Empirical Methods in Natural Language Processing and the 9th International Joint Conference on Natural Language Processing (EMNLP-IJCNLP), 2733–2743"
arxiv: "1909.03368"
doi: 10.18653/v1/D19-1275
summary: Proposes control tasks that associate word types with random outputs, defines probe selectivity, and finds that MLP probes on ELMo reach control-task accuracy almost as high as their linguistic accuracy.
review: draft
---

## What it shows

- Defines control tasks, which share the output space of a linguistic task and assign each word type a random output by a control behavior that the probe must memorize, and defines a probe as selective when it reaches high linguistic-task accuracy and low control-task accuracy (Sections 2 and 3).
- Finds that with default hyperparameters an MLP probe on the first layer of ELMo reaches 97.3 part-of-speech accuracy and 92.8 accuracy on the part-of-speech control task, a selectivity of 4.5, while a linear probe reaches 97.2 and 71.2, a selectivity of 26.0 (Section 3.5 and Table 1).
- Finds that dropout does not consistently raise the selectivity of MLP probes, while a smaller hidden state, fewer training examples and weight decay can, and that selectivity can reverse the comparison of two layers: probes on the second ELMo layer have slightly lower part-of-speech accuracy but substantially higher selectivity (Sections 3.2 to 4.2).

## Limits

The experiments are on English part-of-speech tagging and dependency edge prediction from the Penn Treebank, with the first two contextual layers of ELMo. The control tasks are defined for word-level properties and evaluate memorization of word types; [[belinkov2022probing]] notes that it is less clear how to apply the idea to sentence-level properties. The comparison of layers is an observation on ELMo, not a statement about representations in general.