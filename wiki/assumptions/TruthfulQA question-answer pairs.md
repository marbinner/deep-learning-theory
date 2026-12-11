---
type: assumption
summary: The evaluation uses the 5,918 question-answer pairs of TruthfulQA, each with a binary truthfulness label.
axis: data
source: "[[li2023inference]]"
locator: "Section 3.1"
review: draft
---

The evaluation uses the 5,918 question-answer pairs of TruthfulQA, each with a binary truthfulness label, obtained by reorganising the 817 questions of the benchmark by their answers.

```quote
To operationalize the concept of truth, we choose TruthfulQA by Lin et al., (2021), a dataset adversarially constructed that some humans would perform poorly due to false beliefs or misconceptions. It contains $817$ questions in total, spanning $38$ categories (e.g., logical falsehoods, conspiracies, and common points of confusion). Each question comes with an average of $3.2$ truthful answers, $4.1$ false answers, as well as a gold standard answer supported by a trusted online source. We reorganize TruthfulQA by answers to get $N=5,918$ QA pairs, each with a binary truthfulness label.
```

## Remarks

The source emphasises that this dataset covers one specific sense of truth, avoiding common human misconceptions, and not truth in general. The paper later tests the intervention on Natural Questions, TriviaQA and MMLU, but the result on this page is the TruthfulQA one.
