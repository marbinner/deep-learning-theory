---
type: definition
kind: object
summary: A question is answered from a fixed set of retrieved documents in which exactly one contains the answer and the rest are distractors, and the order of the documents is varied.
axis: [data, target]
source: "[[liu2024lost]]"
locator: "Section 2.1"
review: draft
---

**Multi-document question answering** is a task in which a language model is given a question and $k$ documents, exactly one of which contains the answer, and must answer the question from them. The other $k-1$ documents are distractors, retrieved for the question and not containing the answer. The number $k$ sets the length of the input context, and the position of the answering document among the $k$ is a separate variable: the documents are reordered, with the question and the instruction kept fixed, so that the answering document stands at the beginning, the middle or the end of the context.

```quote
In the multi-document question answering task, the model inputs are (i) a question to answer and (ii) $k$ documents (e.g., passages from Wikipedia), where exactly one of the documents contains the answer to the question and $k-1$ “distractor” documents do not. This task requires the model to access the document that contains the answer within its input context and use it to answer the question.
```

## Remarks

The task is the one used by [[liu2024lost]], who instantiate it with questions and passages from NaturalQuestions-Open: the answering passage is the Wikipedia paragraph that the annotations give, and the distractors are the passages that a retrieval system ranks highest among those that do not contain an annotated answer. Reordering the documents does not change the desired answer, which is what makes position a controlled variable. The paper reports that the same trends hold when the distractors are drawn at random, and when their order is shuffled and the prompt says so.
