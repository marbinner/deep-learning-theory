---
type: paper
title: "Un Ministral, des Ministraux"
authors: [Mistral team]
year: 2024
venue: "Mistral AI blog"
url: https://mistral.ai/news/ministraux
aliases: ["Ministraux announcement", "les Ministraux announcement"]
summary: Mistral AI's announcement of Ministral 3B and Ministral 8B of 16 October 2024, the edge models with up to 128k-token context, the interleaved sliding-window attention of Ministral 8B and the Mistral Research License.
review: draft
---

## What it shows

- On 16 October 2024, on the first anniversary of Mistral 7B, Mistral AI introduced Ministral 3B and Ministral 8B, "two new state-of-the-art models for on-device computing and at-the-edge use cases" that it calls les Ministraux.
- Both models support up to 128k context length, currently 32k on vLLM, and Ministral 8B has a special interleaved sliding-window attention pattern for faster and memory-efficient inference.
- The models set a new frontier in knowledge, commonsense, reasoning, function-calling and efficiency in the sub-10B category, and can be used or tuned for tasks from orchestrating agentic workflows to creating specialist task workers.
- The announcement table lists the licences of the two models: Ministral 8B under the Mistral Commercial License and the Mistral Research License, Ministral 3B under the Mistral Commercial License, and says that the model weights for Ministral 8B Instruct are available for research use. The [[Ministral 8B]] entry names this announcement for its release date and its licences, and takes its `source` from the model card, [[Ministral 8B Instruct model card]].

## Limits

- The announcement gives no architecture numbers: no layer count, width, feed-forward width, head counts or vocabulary. Those are read from the model card and the configuration file of the released weights.
- It gives no number of training tokens, no optimizer, no learning-rate schedule, no batch size and no precision of training, and no description of the pretraining data beyond the model card's "a large proportion of multilingual and code data".
- It does not state the licence of the base weights, and it gives no post-training recipe.
