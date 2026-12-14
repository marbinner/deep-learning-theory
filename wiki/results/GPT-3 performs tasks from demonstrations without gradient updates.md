---
type: result
summary: GPT-3 improves on many NLP tasks when demonstrations are placed in the prompt, with no gradient updates or fine-tuning, and the gain grows with model size.
rigor: empirical
provenance: published
source: "[[brown2020language]]"
locator: "Sections 1, 2.4 and 3"
models: ["[[GPT-3]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On over two dozen NLP datasets, GPT-3 is evaluated in three conditions: zero-shot, one-shot, and few-shot with typically 10 to 100 demonstrations, up to what the 2048-token context window holds. It is applied without gradient updates or fine-tuning in every setting. Few-shot performance is sometimes competitive with or better than fine-tuned state of the art: 71.2% on [[TriviaQA]] and 85.0 F1 on CoQA. On most tasks, performance improves as the number of demonstrations in the prompt grows, and the paper reports that the gap between zero-shot, one-shot and few-shot performance often grows with model capacity across the eight models trained, "perhaps suggesting that larger models are more proficient meta-learners". Performance is close to chance on some tasks, including natural language inference and parts of reading comprehension.

## Method

Empirical. [[brown2020language]] train GPT-3 and seven smaller models, describe the evaluation in Section 2.4, and report the comparisons in Section 3; the number of demonstrations is chosen on the development set and is at most what the 2048-token context window holds.

## Remarks

- The result is a statement about task performance, not about a mechanism. The paper says that it is unclear whether few-shot learning learns new tasks from scratch at inference time or recognizes tasks that were learned during pretraining, and that where a task lies on that spectrum may vary from task to task.
- The paper also notes that contamination of the pretraining corpus by benchmark data can inflate results, and marks or removes the datasets where it finds this.
