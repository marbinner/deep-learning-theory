---
type: definition
kind: procedure
axis: algorithm
summary: In-context learning in which the prompt holds hundreds or thousands of input-output demonstrations, or only the problems in Unsupervised ICL, which a long context window makes possible.
source: "[[agarwal2024manyshot]]"
locator: "Abstract and Section 1"
review: draft
---

**Many-shot in-context learning** is [[In-context learning|in-context learning]] in which the prompt holds hundreds or thousands of demonstrations, an input-output pair each, or only the problems in Unsupervised ICL, rather than the handful of examples of the few-shot regime. The parameters of the model do not change: the demonstrations are read in the forward pass, and the answer to the query input is produced conditioned on them. The regime became available when context windows grew from a few thousand tokens to hundreds of thousands or a million, and [[agarwal2024manyshot]] test up to 8192 demonstrations and prompts of about one million tokens.

```quote
Large language models (LLMs) excel at few-shot in-context learning (ICL) – learning from a few input-output examples (“shots”) provided in context at inference, without any weight updates. Newly expanded context windows allow us to investigate ICL with hundreds or thousands of examples – the many-shot regime.
```

## Remarks

- The condition is on the algorithm, not on the data: it fixes how the answer is produced, namely from a prompt with many demonstrations and no weight update, and says nothing about the task.
- The source gives no exact threshold at which the regime begins. It counts a prompt of hundreds or thousands of demonstrations as many-shot, and its largest runs use 8192 demonstrations; the boundary between few-shot and many-shot is therefore a matter of degree, and the statements that assume this definition name the number of demonstrations they used in their own text.
- The demonstrations are input-output pairs, as in [[In-context learning (definition)]], but the definition does not require them to come from a function class: they may be problems with chain-of-thought rationales or translated sentences. In Unsupervised ICL the prompt holds only the problems, with no solutions, and [[agarwal2024manyshot]] count that prompt as many-shot too.
