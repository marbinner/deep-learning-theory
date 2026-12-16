---
type: paper
title: "Rethinking the Role of Demonstrations: What Makes In-Context Learning Work?"
authors: [Sewon Min, Xinxi Lyu, Ari Holtzman, Mikel Artetxe, Mike Lewis, Hannaneh Hajishirzi, Luke Zettlemoyer]
year: 2022
venue: "Proceedings of the 2022 Conference on Empirical Methods in Natural Language Processing (EMNLP), 11048–11064"
arxiv: "2202.12837"
doi: 10.18653/v1/2022.emnlp-main.759
summary: Shows that replacing gold labels with random labels in demonstrations barely reduces in-context performance across 12 model settings of 6 decoder-only language models and 26 classification and multiple-choice datasets.
review: draft
---

## What it shows

- Compares in-context learning with no demonstrations, with gold labels and with random labels, on 26 classification and multiple-choice datasets and 6 decoder-only dense language models from 774 million to 175 billion parameters, each read with a direct and a channel inference method: 12 models in all.
- Replacing gold labels by random labels costs 0 to 5 percentage points for nearly all models; on average 2.6 points for classification and 1.7 points for multiple-choice tasks, with a few dataset-model pairs falling by much more. Performance with random labels is close to performance with gold labels.
- The drop is likewise small when the number of demonstrations varies (0.8 to 1.6 percentage points, with an exception of 4.4 in classification at $k=4$), measured on Channel MetaICL and Direct GPT-J, which the paper names as the best models under 13B in each task category, and the trend also holds with hand-written templates, for which it names no models. When the fraction of correct labels varies, always using incorrect labels beats no demonstrations on the model-task pairs the paper reports — MetaICL in classification, MetaICL in multi-choice and GPT-J in multi-choice — with GPT-J in classification as the exception.
- Identifies three other aspects of demonstrations that do matter: the label space, the distribution of the input text, and the format of the input-label pairing, and measures each on its own. Keeping the format retains most of the gain when only the inputs or only the label set are used: 95% and 82% of the improvement with Direct MetaICL, and 82%, 87%, 86% and 75% with the channel models.
- Concludes that under a strict definition of learning as capturing the input-label correspondence given in the training data the models do not learn new tasks at test time and may use the prior from pretraining instead, and that under a broader definition, which includes adapting to the input and label distributions and the format the demonstrations suggest, they do learn the task.

## Limits

The experiments cover classification and multiple-choice tasks only, not generation. The paper notes that synthetic tasks with limited inputs may rely on gold labels more, and that individual dataset-model pairs can differ substantially.
