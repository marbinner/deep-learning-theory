---
type: paper
title: "Rethinking the Role of Demonstrations: What Makes In-Context Learning Work?"
authors: [Sewon Min, Xinxi Lyu, Ari Holtzman, Mikel Artetxe, Mike Lewis, Hannaneh Hajishirzi, Luke Zettlemoyer]
year: 2022
venue: "Proceedings of the 2022 Conference on Empirical Methods in Natural Language Processing (EMNLP), 11048–11064"
arxiv: "2202.12837"
doi: 10.18653/v1/2022.emnlp-main.759
summary: Shows that replacing gold labels with random labels in demonstrations barely reduces in-context performance across 12 language models and 26 classification and multiple-choice datasets.
review: draft
---

## What it shows

- Compares in-context learning with no demonstrations, with gold labels, and with random labels, on 26 classification and multiple-choice datasets and 12 decoder-only language models from 774 million to 175 billion parameters.
- Replacing gold labels by random labels costs 0 to 5 percentage points for nearly all models; on average 2.6 points for classification and 1.7 points for multiple-choice tasks, with a few dataset-model pairs falling by much more. Performance with random labels stays well above no demonstrations.
- Finding holds across the number of demonstrations, with manual templates, and when varying the fraction of correct labels; always using incorrect labels still beats no demonstrations on most models.
- Identifies three other aspects of demonstrations that do matter: the label space, the distribution of the input text, and the format of the input-label pairing. Removing the input-label mapping but keeping these gives much of the gain.
- Concludes that under a strict definition of learning the models do not learn new input-label mappings at test time, while they do adapt to the input distribution, label space and format.

## Limits

The experiments cover classification and multiple-choice tasks only, not generation. The paper notes that synthetic tasks with limited inputs may rely on gold labels more, and that individual dataset-model pairs can differ substantially.
