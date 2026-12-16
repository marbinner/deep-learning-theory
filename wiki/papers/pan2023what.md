---
type: paper
title: "What In-Context Learning \"Learns\" In-Context: Disentangling Task Recognition and Task Learning"
authors: [Jane Pan, Tianyu Gao, Howard Chen, Danqi Chen]
year: 2023
venue: "Findings of the Association for Computational Linguistics: ACL 2023"
arxiv: "2305.09731"
summary: Separates in-context learning into task recognition, seen across model scales with randomly labelled demonstrations, and task learning of unseen label mappings, which emerges with model scale and more demonstrations.
review: draft
---

## What it shows

- Defines task recognition (TR) as recognizing a task from the inputs and label set of demonstrations and using pretraining priors without the input–label pairings, and task learning (TL) as learning a new input–label mapping from the demonstrations (Section 2).
- Divides the prompt into three label settings on 16 natural-language classification datasets: Gold with natural prompts and correct labels, Random with the same prompts and labels drawn uniformly from the label space (TR only), and Abstract with minimal prompts and abstract labels mapped by a random bijection never seen in pretraining (TL) (Sections 2 and 3.1).
- Reports across GPT-3, LLaMA and OPT families that the Random setting performs above the random baseline at every model size and with few examples, and stays roughly flat with model size and number of demonstrations, so TR does not scale (Section 4.1).
- Reports that Abstract performance is below Random for small models and few demonstrations, and rises steeply with model size and number of demonstrations; with 16 examples OPT-66B and davinci match Gold under a new label mapping, so TL is enabled by scale and improves with more demonstrations (Section 4.1).

## Limits

- The experiments are on classification tasks only, and the paper says other task types are left for future work (Limitations).
- The paper says it does not identify the mechanism by which models learn the abstract mapping, and that mapping the demonstrations back to pretraining concepts could still be considered an advanced form of task recognition (Limitations).
- The task-learning trend is flatter for natural language inference than for sentiment analysis, and the paper attributes this to task difficulty (Section 4.2).
