---
type: result
summary: GPT-3 improves on many NLP tasks when demonstrations are placed in the prompt, with no gradient updates or fine-tuning, and the gain grows with model size.
rigor: empirical
provenance: published
source: "[[brown2020language]]"
locator: "Sections 1, 2.4, 3 and 5"
models: ["[[GPT-3]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On over two dozen NLP datasets and several novel tasks, GPT-3 is evaluated in three conditions: zero-shot, one-shot, and few-shot with typically 10 to 100 demonstrations, up to what the 2048-token context window holds. It is applied without gradient updates or fine-tuning in every setting. Few-shot performance is sometimes competitive with or occasionally better than fine-tuned state of the art: 71.2% on [[TriviaQA]], state-of-the-art relative to fine-tuned models in the same closed-book setting, and 85.0 F1 on CoQA, only a few points behind state-of-the-art fine-tuned models. On most tasks, performance improves as the number of demonstrations in the prompt grows, and the paper reports that the gap between zero-shot, one-shot and few-shot performance often grows with model capacity across the eight models trained, "perhaps suggesting that larger models are more proficient meta-learners". In one-shot or few-shot evaluation, performance does little better than chance on some tasks, including natural language inference tasks such as ANLI and a subset of reading comprehension tasks.

```quote
Specifically, we evaluate GPT-3 on over two dozen NLP datasets, as well as several novel tasks designed to test rapid adaptation to tasks unlikely to be directly contained in the training set. [...] For each task, we evaluate GPT-3 under 3 conditions: (a) “few-shot learning”, or in-context learning where we allow as many demonstrations as will fit into the model’s context window (typically 10 to 100), (b) “one-shot learning”, where we allow only one demonstration, and (c) “zero-shot” learning, where no demonstrations are allowed and only an instruction in natural language is given to the model. [...] We emphasize that these “learning” curves involve no gradient updates or fine-tuning, just increasing numbers of demonstrations given as conditioning. [...] Broadly, on NLP tasks GPT-3 achieves promising results in the zero-shot and one-shot settings, and in the the few-shot setting is sometimes competitive with or even occasionally surpasses state-of-the-art (despite state-of-the-art being held by fine-tuned models). [...] one notable pattern is that the gap between zero-, one-, and few-shot performance often grows with model capacity, perhaps suggesting that larger models are more proficient meta-learners.
```

## Method

Empirical. [[brown2020language]] train GPT-3 and seven smaller models, describe the evaluation in Section 2.4, and report the comparisons in Section 3; when a separate development and test set are available, a few values of the number of demonstrations are tried on the development set and the best is run on the test set, and the number is at most what the 2048-token context window holds.

## Remarks

- The result is a statement about task performance, not about a mechanism. The paper says that it is unclear whether few-shot learning learns new tasks from scratch at inference time or recognizes tasks that were learned during pretraining, and that where GPT-3 lies on that spectrum may vary from task to task.
- The paper also notes that contamination of the pretraining corpus by benchmark data can inflate results, and for the few datasets where it finds this it either does not report results or notes them with an asterisk, depending on the severity.
